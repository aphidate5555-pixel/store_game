//! Read an offline Supabase export. IDs are remapped through slug and product code.
//! Import into a new local directory, inspect, then sync-r2.
use crate::media::{self, Storage};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use sqlx::SqlitePool;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

fn text<'a>(row: &'a Value, field: &str) -> &'a str {
    row[field].as_str().unwrap_or("")
}
fn required<'a>(row: &'a Value, field: &str) -> Result<&'a str> {
    let name = text(row, field);
    ensure!(!name.trim().is_empty(), "Missing {field}");
    Ok(name)
}
fn flag(row: &Value, field: &str) -> Result<bool> {
    row[field]
        .as_bool()
        .with_context(|| format!("Missing boolean {field}"))
}
async fn source(root: &Path, bucket: &str, name: &str) -> Result<Vec<u8>> {
    ensure!(
        !name.is_empty()
            && name
                .split('/')
                .all(|s| !s.is_empty() && s != ".." && s != "." && !s.contains(['\\', ':'])),
        "Invalid media path"
    );
    let base = root.join(bucket).canonicalize()?;
    let file = base
        .join(name)
        .canonicalize()
        .with_context(|| format!("Missing {bucket}/{name}"))?;
    ensure!(
        file.starts_with(base) && file.is_file() && file.metadata()?.len() <= 4194304,
        "Unsafe or oversized image"
    );
    Ok(tokio::fs::read(file).await?)
}
async fn brand(root: &Path, store: &Storage, name: &str) -> Result<Option<String>> {
    if name.is_empty() {
        return Ok(None);
    }
    let bytes = source(root, "brand-assets", name).await?;
    Ok(Some(media::upload(store, bytes, false).await?.0))
}

pub async fn run(db: &SqlitePool, store: &Storage, root: PathBuf) -> Result<()> {
    let raw: Value = serde_json::from_slice(&std::fs::read(root.join("shop.json"))?)?;
    let row = if let Some(rows) = raw.as_array() {
        ensure!(rows.len() == 1, "Expected one export row");
        &rows[0]
    } else {
        &raw
    };
    let data = match &row["shop"] {
        Value::Null => row.clone(),
        Value::String(json) => serde_json::from_str(json)?,
        v => v.clone(),
    };
    let s = &data["settings"];
    let sections = &data["sections"];
    let products = data["products"].as_array().context("Missing products")?;
    let games = data["games"].as_array().context("Missing games")?;
    let photos = data["photos"].as_array().context("Missing photos")?;
    let mut tx = db.begin_with("BEGIN IMMEDIATE").await?;
    let existing: i64 = sqlx::query_scalar("SELECT count(*) FROM games")
        .fetch_one(&mut *tx)
        .await?;
    ensure!(
        existing == 0,
        "Database already contains games. Use a fresh JETEZ_DATA directory."
    );
    let name = match text(s, "store_name") {
        "" | "ร้านไอดีพร้อมเล่น" => "JetEz ShopVtwo",
        other => other,
    };
    let logo = brand(&root, store, text(s, "logo_path")).await?;
    let banner = brand(&root, store, text(&sections["hero"], "image_path")).await?;
    sqlx::query("UPDATE settings SET name=?,description=?,phone=?,facebook=?,hours=?,maintenance=?,message=?,logo=?,banner=?,sections=? WHERE id=1")
 .bind(name).bind(text(s,"store_description")).bind(text(s,"whatsapp_number"))
 .bind(if text(s,"facebook_url").is_empty(){"https://www.facebook.com/profile.php?id=61596093682188"}else{text(s,"facebook_url")}).bind(text(s,"business_hours")).bind(flag(s,"maintenance_mode")?)
 .bind(text(s,"maintenance_message")).bind(logo).bind(banner).bind(sections.to_string()).execute(&mut *tx).await?;
    let mut slugs = HashMap::new();
    for g in games {
        let slug = required(g, "slug")?;
        ensure!(
            slugs.insert(required(g, "id")?, slug).is_none(),
            "Duplicate game ID"
        );
        let image = brand(&root, store, text(g, "image_path")).await?;
        sqlx::query("INSERT INTO games(slug,name,enabled,position,image) VALUES(?,?,?,?,?)")
            .bind(slug)
            .bind(required(g, "name")?)
            .bind(flag(g, "is_enabled")?)
            .bind(g["position"].as_i64().unwrap_or(0))
            .bind(image)
            .execute(&mut *tx)
            .await?;
    }
    let mut codes = HashMap::new();
    for p in products {
        let code = required(p, "product_code")?;
        ensure!(
            codes.insert(required(p, "id")?, code).is_none(),
            "Duplicate product ID"
        );
        let slug = *slugs.get(required(p, "game_id")?).context("Missing game")?;
        let value = |key: &str, currency: &str| {
            p[key].as_i64().or_else(|| {
                if text(p, "currency") == currency {
                    p["price_amount"].as_i64()
                } else {
                    None
                }
            })
        };
        sqlx::query("INSERT INTO products(code,game,name,description,thb,lak,status,visible,featured,rank,heroes,skins,binding,created)
 VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?)")
 .bind(code).bind(slug).bind(required(p,"name")?).bind(text(p,"description"))
 .bind(value("price_thb","THB")).bind(value("price_lak","LAK")).bind(required(p,"status")?)
 .bind(flag(p,"is_visible")?).bind(!p["featured_at"].is_null()).bind(text(p,"rank"))
 .bind(p["hero_count"].as_i64().unwrap_or(0)).bind(p["skin_count"].as_i64().unwrap_or(0))
 .bind(text(p,"binding")).bind(required(p,"created_at")?).execute(&mut *tx).await?;
    }
    for photo in photos {
        let code = *codes
            .get(required(photo, "product_id")?)
            .context("Missing product")?;
        let input = source(&root, "product-media", required(photo, "full_path")?).await?;
        let (full, thumb) = media::upload(store, input, true).await?;
        sqlx::query("INSERT INTO photos(code,position,image,thumbnail) VALUES(?,?,?,?)")
            .bind(code)
            .bind(
                photo["position"]
                    .as_i64()
                    .context("Missing photo position")?,
            )
            .bind(full)
            .bind(thumb)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    println!(
        "Imported {} games, {} products, {} photos",
        games.len(),
        products.len(),
        photos.len()
    );
    Ok(())
}
