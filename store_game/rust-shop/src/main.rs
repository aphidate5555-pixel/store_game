mod admin;
mod catalog;
mod import;
mod media;
mod ui;

use anyhow::{Result, ensure};
use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
};
use std::{env, path::PathBuf, sync::Arc, time::Duration};

#[derive(Clone)]
struct App {
    db: SqlitePool,
    media: media::Storage,
    auth: Arc<admin::Auth>,
    demo: bool,
}

#[derive(Debug)]
struct Error(StatusCode, &'static str);
type Web<T> = std::result::Result<T, Error>;
fn invalid() -> Error {
    Error(StatusCode::BAD_REQUEST, "ข้อมูลไม่ถูกต้อง โปรดตรวจสอบและลองใหม่")
}
fn missing() -> Error {
    Error(StatusCode::NOT_FOUND, "ไม่พบรายการนี้")
}
fn internal(e: impl std::fmt::Display) -> Error {
    eprintln!("Request failed: {e}");
    Error(
        StatusCode::INTERNAL_SERVER_ERROR,
        "ระบบไม่พร้อมให้บริการ กรุณาลองใหม่",
    )
}
impl From<sqlx::Error> for Error {
    fn from(e: sqlx::Error) -> Self {
        match e {
            sqlx::Error::RowNotFound => missing(),
            sqlx::Error::Database(ref db)
                if db.is_unique_violation()
                    || db.is_check_violation()
                    || db.is_foreign_key_violation() =>
            {
                invalid()
            }
            _ => internal(e),
        }
    }
}
impl IntoResponse for Error {
    fn into_response(self) -> Response {
        (self.0, self.1).into_response()
    }
}

async fn database(file: PathBuf) -> Result<SqlitePool> {
    let config = SqliteConnectOptions::new()
        .filename(file)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5));
    let db = SqlitePoolOptions::new()
        .max_connections(4)
        .connect_with(config)
        .await?;
    sqlx::migrate!().run(&db).await?;
    Ok(db)
}

fn router(app: App) -> Router {
    Router::new()
 .route("/",get(catalog::home))
 .route("/games",get(catalog::games))
 .route("/games/{slug}",get(catalog::category))
 .route("/products",get(catalog::list))
 .route("/products/{code}",get(catalog::detail))
 .route("/contact",get(catalog::contact))
 .route("/media/{key}",get(media::read))
 .route("/health",get(async |axum::extract::State(app):axum::extract::State<App>|->Web<&'static str>{
 sqlx::query("SELECT id FROM settings").fetch_one(&app.db).await?;
 Ok("ok")
 }))
 .merge(ui::assets())
 .merge(admin::routes().route_layer(axum::middleware::from_fn_with_state(app.clone(), admin::guard)))
 .layer(DefaultBodyLimit::max(4*1024*1024))
 .layer(axum::middleware::map_response(async |mut r:Response| {
 let h=r.headers_mut();
 h.insert(header::X_CONTENT_TYPE_OPTIONS,"nosniff".parse().unwrap());
 h.insert(header::CONTENT_SECURITY_POLICY,"default-src 'self'; script-src 'none'; object-src 'none'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'".parse().unwrap());
 h.insert(header::REFERRER_POLICY,"no-referrer".parse().unwrap());
 h.entry(header::CACHE_CONTROL).or_insert("no-store".parse().unwrap());
 r
 }))
 .with_state(app)
}

#[tokio::main]
async fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let cmd = args.next().unwrap_or_else(|| "serve".into());
    if cmd == "hash-password" {
        return admin::hash_password();
    }
    ensure!(
        matches!(cmd.as_str(), "serve" | "demo" | "import" | "sync-r2"),
        "Use serve, demo, import, sync-r2 or hash-password"
    );
    let demo = cmd == "demo";
    let dir = PathBuf::from(env::var("JETEZ_DATA").unwrap_or_else(|_| "data".into()));
    let dir = if demo { dir.join("demo") } else { dir };
    std::fs::create_dir_all(&dir)?;
    let db = database(dir.join("shop.sqlite")).await?;
    let local = media::local(&dir)?;
    if cmd == "sync-r2" {
        return media::sync(&db, local, media::r2()?).await;
    }
    if cmd == "import" {
        ensure!(
            env::var("JETEZ_STORAGE").unwrap_or_else(|_| "local".into()) == "local",
            "Import locally before sync-r2"
        );
        return import::run(
            &db,
            &local,
            args.next()
                .ok_or_else(|| anyhow::anyhow!("Supply export folder"))?
                .into(),
        )
        .await;
    }
    let media = if !demo && env::var("JETEZ_STORAGE").unwrap_or_default() == "r2" {
        media::r2()?
    } else {
        ensure!(
            demo || matches!(env::var("JETEZ_STORAGE").as_deref(), Err(_) | Ok("local")),
            "JETEZ_STORAGE must be local or r2"
        );
        local
    };
    if demo {
        let mut tx = db.begin().await?;
        if sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM games")
            .fetch_one(&mut *tx)
            .await?
            == 0
        {
            sqlx::raw_sql(include_str!("demo.sql"))
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
    }
    let bind = env::var("JETEZ_BIND").unwrap_or_else(|_| "127.0.0.1:3080".into());
    let auth = Arc::new(admin::Auth::new(&bind)?);
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    println!("JetEz {} listening on {}", cmd, listener.local_addr()?);
    axum::serve(
        listener,
        router(App {
            db,
            media,
            auth,
            demo,
        }),
    )
    .with_graceful_shutdown(async {
        let _ = tokio::signal::ctrl_c().await;
    })
    .await?;
    Ok(())
}
