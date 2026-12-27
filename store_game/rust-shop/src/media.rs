use crate::{App, Web, internal, missing};
use anyhow::{Context, Result, ensure};
use axum::{
    extract::{Path, State},
    http::header,
    response::IntoResponse,
};
use object_store::{ObjectStore, aws::AmazonS3Builder, local::LocalFileSystem, path::Path as Key};
use std::{env, sync::Arc};
use uuid::Uuid;

pub type Storage = Arc<dyn ObjectStore>;

pub fn local(dir: &std::path::Path) -> Result<Storage> {
    let root = dir.join("media");
    std::fs::create_dir_all(&root)?;
    Ok(Arc::new(LocalFileSystem::new_with_prefix(root)?))
}

pub fn r2() -> Result<Storage> {
    let required = |k: &str| {
        env::var(k)
            .ok()
            .filter(|v| !v.is_empty())
            .with_context(|| format!("Missing {k}"))
    };
    let id = required("R2_ACCOUNT_ID")?;
    ensure!(
        id.len() == 32 && id.bytes().all(|c| c.is_ascii_hexdigit()),
        "Invalid R2 account ID"
    );
    let store = AmazonS3Builder::new()
        .with_endpoint(format!("https://{id}.r2.cloudflarestorage.com"))
        .with_bucket_name(required("R2_BUCKET")?)
        .with_region("auto")
        .with_access_key_id(required("R2_ACCESS_KEY_ID")?)
        .with_secret_access_key(required("R2_SECRET_ACCESS_KEY")?)
        .build()?;
    Ok(Arc::new(store))
}

pub async fn read(State(app): State<App>, Path(key): Path<String>) -> Web<impl IntoResponse> {
    // A private bucket must not become a general-purpose public file server.
    let allowed: bool = sqlx::query_scalar(
        "SELECT NOT maintenance AND
 (logo=?1 OR banner=?1 OR EXISTS(SELECT 1 FROM games WHERE enabled AND image=?1)
 OR EXISTS(SELECT 1 FROM photos JOIN catalog USING(code) WHERE image=?1 OR thumbnail=?1))
 FROM settings",
    )
    .bind(&key)
    .fetch_one(&app.db)
    .await?;
    if !allowed {
        return Err(missing());
    }
    let obj = app
        .media
        .get(&Key::from(key))
        .await
        .map_err(|_| missing())?;
    let data = obj.bytes().await.map_err(internal)?;
    Ok((
        [
            (header::CONTENT_TYPE, "image/webp"),
            (header::CACHE_CONTROL, "private,max-age=300"),
        ],
        data,
    ))
}

fn encode(input: Vec<u8>, thumb: bool) -> Result<Vec<Vec<u8>>> {
    use image::{ImageDecoder, ImageReader};
    use std::io::Cursor;
    ensure!(input.len() <= 4 * 1024 * 1024, "Image exceeds 4 MiB");
    let reader = ImageReader::new(Cursor::new(input)).with_guessed_format()?;
    let mut decoder = reader.into_decoder()?;
    let (w, h) = decoder.dimensions();
    ensure!(
        w > 0 && h > 0 && w <= 16384 && h <= 16384 && u64::from(w) * u64::from(h) <= 16_000_000,
        "Image size out of range"
    );
    let orientation = decoder.orientation()?;
    let mut img = image::DynamicImage::from_decoder(decoder)?;
    img.apply_orientation(orientation);
    let mut files = vec![];
    for limit in if thumb { &[1600, 640][..] } else { &[1920][..] } {
        let scaled = if img.width().max(img.height()) > *limit {
            img.thumbnail(*limit, *limit)
        } else {
            img.clone()
        };
        let pixels = scaled.to_rgba8();
        files.push(
            webp::Encoder::from_rgba(&pixels, pixels.width(), pixels.height())
                .encode(83.)
                .to_vec(),
        );
    }
    Ok(files)
}
pub async fn upload(
    store: &Storage,
    input: Vec<u8>,
    thumbnail: bool,
) -> Result<(String, Option<String>)> {
    let files = tokio::task::spawn_blocking(move || encode(input, thumbnail)).await??;
    let mut keys = vec![];
    for bytes in files {
        let filename = format!("{}.webp", Uuid::new_v4().simple());
        if let Err(error) = store.put(&Key::from(filename.clone()), bytes.into()).await {
            for key in keys {
                let _ = store.delete(&Key::from(key)).await;
            }
            return Err(error.into());
        }
        keys.push(filename);
    }
    Ok((keys.remove(0), keys.pop()))
}

// Copy only referenced files, verify each write, leave all local originals intact.
pub async fn sync(db: &sqlx::SqlitePool, src: Storage, dst: Storage) -> Result<()> {
    let keys=sqlx::query_scalar::<_,String>("SELECT image FROM photos UNION SELECT thumbnail FROM photos
 UNION SELECT image FROM games WHERE image IS NOT NULL UNION SELECT logo FROM settings WHERE logo IS NOT NULL
 UNION SELECT banner FROM settings WHERE banner IS NOT NULL").fetch_all(db).await?;
    for k in &keys {
        let path = Key::from(k.as_str());
        let data = src.get(&path).await?.bytes().await?;
        match dst.get(&path).await {
            Ok(existing) => ensure!(
                existing.bytes().await? == data,
                "Existing R2 object differs: {k}"
            ),
            Err(object_store::Error::NotFound { .. }) => {
                dst.put(&path, data.clone().into()).await?;
                ensure!(
                    dst.get(&path).await?.bytes().await? == data,
                    "Verification failed for {k}"
                );
            }
            Err(e) => return Err(e.into()),
        }
    }
    println!("Verified {} objects", keys.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use object_store::memory::InMemory;

    #[tokio::test]
    async fn copies_and_verifies_referenced_media_only() -> Result<()> {
        // SQLite in-memory databases are private to one connection.
        let db = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await?;
        sqlx::migrate!().run(&db).await?;
        let local: Storage = Arc::new(InMemory::new());
        let backup: Storage = Arc::new(InMemory::new());
        let (key, _) = upload(
            &local,
            include_bytes!("../../public/art/jetez.webp").to_vec(),
            false,
        )
        .await?;
        sqlx::query("UPDATE settings SET logo=?")
            .bind(&key)
            .execute(&db)
            .await?;
        local.put(&Key::from("unused"), "unused".into()).await?;
        sync(&db, local.clone(), backup.clone()).await?;
        sync(&db, local.clone(), backup.clone()).await?;
        assert!(backup.get(&Key::from("unused")).await.is_err());
        let path = Key::from(key);
        backup.put(&path, "existing".into()).await?;
        assert!(sync(&db, local, backup.clone()).await.is_err());
        assert_eq!(backup.get(&path).await?.bytes().await?, "existing");
        Ok(())
    }
}
