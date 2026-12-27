use crate::{
    App, Error, Web,
    catalog::{self, Game, Product},
    internal, invalid, media,
    ui::page,
};
use anyhow::{Result, ensure};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use axum::{
    Form, Router,
    extract::{Multipart, Path, Request, State},
    http::{HeaderMap, StatusCode, header},
    middleware::Next,
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
};
use leptos::prelude::*;
use serde::Deserialize;
use std::{
    collections::HashMap,
    env,
    sync::Mutex,
    time::{Duration, Instant},
};
use uuid::Uuid;

const TTL: u64 = 8 * 3600;
pub struct Auth {
    hash: Option<String>,
    origin: String,
    sessions: Mutex<HashMap<String, Instant>>,
    attempts: Mutex<Vec<Instant>>,
}
impl Auth {
    pub fn new(bind: &str) -> Result<Self> {
        let hash = env::var("JETEZ_ADMIN_HASH").ok();
        let origin = env::var("JETEZ_ORIGIN").unwrap_or_else(|_| format!("http://{bind}"));
        if let Some(h) = &hash {
            let parsed =
                PasswordHash::new(h).map_err(|_| anyhow::anyhow!("Invalid JETEZ_ADMIN_HASH"))?;
            ensure!(
                parsed.algorithm.as_str() == "argon2id",
                "Use an Argon2id hash"
            );
            let url = url::Url::parse(&origin)?;
            ensure!(
                origin == url.origin().ascii_serialization()
                    && (url.scheme() == "https"
                        || (url.scheme() == "http"
                            && matches!(url.host_str(), Some("localhost" | "127.0.0.1")))),
                "Set JETEZ_ORIGIN to the HTTPS origin without trailing slash"
            );
        }
        Ok(Self {
            hash,
            origin,
            sessions: Mutex::default(),
            attempts: Mutex::default(),
        })
    }
    fn cookie(&self, id: &str, age: u64) -> String {
        let secure = if self.origin.starts_with("https://") {
            "; Secure"
        } else {
            ""
        };
        format!("jetez_session={id}; Max-Age={age}; Path=/admin; HttpOnly; SameSite=Strict{secure}")
    }
    fn token(headers: &HeaderMap) -> &str {
        headers
            .get(header::COOKIE)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| {
                v.split(';')
                    .find_map(|c| c.trim().strip_prefix("jetez_session="))
            })
            .unwrap_or("")
    }
}

pub fn hash_password() -> Result<()> {
    let mut password = String::new();
    std::io::stdin().read_line(&mut password)?;
    let password = password.trim_end_matches(['\r', '\n']);
    ensure!(
        password.len() >= 12 && password.len() <= 256,
        "Password must contain 12 to 256 bytes"
    );
    let salt = SaltString::encode_b64(Uuid::new_v4().as_bytes()).unwrap();
    println!(
        "{}",
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map_err(|_| anyhow::anyhow!("Hash failed"))?
    );
    Ok(())
}
pub fn routes() -> Router<App> {
    Router::new()
        .route("/admin/login", get(login_page).post(login))
        .route("/admin", get(dashboard))
        .route("/admin/logout", post(logout))
        .route("/admin/settings", post(save_settings))
        .route("/admin/games", post(save_game))
        .route("/admin/products", post(save_product))
        .route("/admin/products/{code}", get(edit))
        .route("/admin/media/{key}", get(thumbnail))
        .route("/admin/photos/{code}", post(upload))
        .route("/admin/remove/{code}/{pos}", post(remove))
}

pub async fn guard(State(a): State<App>, req: Request, next: Next) -> Web<Response> {
    if req.method() == "POST"
        && req
            .headers()
            .get(header::ORIGIN)
            .and_then(|h| h.to_str().ok())
            != Some(a.auth.origin.as_str())
    {
        return Err(Error(StatusCode::FORBIDDEN, "ที่มาของคำขอไม่ถูกต้อง"));
    }
    if req.uri().path() != "/admin/login" {
        let active = a
            .auth
            .sessions
            .lock()
            .unwrap()
            .get(Auth::token(req.headers()))
            .is_some_and(|expiry| expiry > &Instant::now());
        if !active {
            return Ok(Redirect::to("/admin/login").into_response());
        }
    }
    Ok(next.run(req).await)
}

async fn login_page(State(a): State<App>) -> Web<Html<String>> {
    let s = catalog::settings(&a.db).await?;
    let off = a.auth.hash.is_none();
    Ok(page(
        &s,
        "เข้าสู่ระบบ",
        view! {
        <section class="wrap panel login"><h1>"เข้าสู่ระบบผู้ดูแล"</h1>
        {off.then(||view!{<p>"ยังไม่ได้ตั้งรหัสผ่านผู้ดูแล ระบบจึงปิดการเข้าสู่ระบบไว้"</p>})}
        <form method="post" action="/admin/login">
        <label>"รหัสผ่าน"<input type="password" name="password" autocomplete="current-password" required disabled=off/></label>
        <button disabled=off>"เข้าสู่ระบบ"</button></form></section>},
        a.demo,
        true,
    ))
}

#[derive(Deserialize)]
struct Login {
    password: String,
}
async fn login(State(a): State<App>, Form(f): Form<Login>) -> Web<Response> {
    let hash = a
        .auth
        .hash
        .clone()
        .ok_or(Error(StatusCode::FORBIDDEN, "ยังไม่เปิดใช้งาน"))?;
    if f.password.len() > 256 {
        return Err(invalid());
    }
    {
        let mut log = a.auth.attempts.lock().unwrap();
        log.retain(|t| t.elapsed() < Duration::from_secs(60));
        if log.len() >= 6 {
            return Err(Error(StatusCode::TOO_MANY_REQUESTS, "กรุณาลองใหม่ในอีกสักครู่"));
        }
        log.push(Instant::now());
    }
    let valid = tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hash).is_ok_and(|h| {
            Argon2::default()
                .verify_password(f.password.as_bytes(), &h)
                .is_ok()
        })
    })
    .await
    .map_err(internal)?;
    if !valid {
        return Err(Error(StatusCode::UNAUTHORIZED, "รหัสผ่านไม่ถูกต้อง"));
    }
    let token = Uuid::new_v4().simple().to_string();
    let mut sessions = a.auth.sessions.lock().unwrap();
    sessions.retain(|_, expiry| *expiry > Instant::now());
    sessions.insert(token.clone(), Instant::now() + Duration::from_secs(TTL));
    Ok((
        [(header::SET_COOKIE, a.auth.cookie(&token, TTL))],
        Redirect::to("/admin"),
    )
        .into_response())
}
async fn logout(State(a): State<App>, headers: HeaderMap) -> Response {
    a.auth
        .sessions
        .lock()
        .unwrap()
        .remove(Auth::token(&headers));
    (
        [(header::SET_COOKIE, a.auth.cookie("", 0))],
        Redirect::to("/admin/login"),
    )
        .into_response()
}

async fn dashboard(State(a): State<App>) -> Web<Html<String>> {
    let s = catalog::settings(&a.db).await?;
    let games = catalog::game_rows(&a.db, true).await?;
    let rows = sqlx::query_as::<_, Product>("SELECT * FROM products ORDER BY created DESC,code")
        .fetch_all(&a.db)
        .await?;
    let body = view! {<div class="wrap admin">
    <div class="row"><h1>"จัดการร้าน"</h1><form method="post" action="/admin/logout"><button>"ออกจากระบบ"</button></form></div>
    <details class="panel"><summary>"ตั้งค่าร้านและสถานะเว็บไซต์"</summary>
    <form method="post" action="/admin/settings" class="fields">
    <label>"ชื่อร้าน"<input name="name" required maxlength="80" value=s.name.clone()/></label>
    <label>"เบอร์ WhatsApp พร้อมรหัสประเทศ"<input name="phone" value=s.phone.clone() placeholder="ตัวเลข 8–15 หลัก"/></label>
    <label>"Facebook"<input name="facebook" type="url" value=s.facebook.clone()/></label>
    <label>"เวลาทำการ"<input name="hours" value=s.hours.clone()/></label>
    <label>"คำอธิบาย"<textarea name="description">{s.description.clone()}</textarea></label>
    <label>"ข้อความปิดปรับปรุง"<textarea name="message">{s.message.clone()}</textarea></label>
    <label><input name="maintenance" type="checkbox" checked=s.maintenance/>" ปิดปรับปรุง"</label>
    <button>"บันทึกการตั้งค่า"</button></form></details>
    <details class="panel"><summary>"จัดการหมวดเกม"</summary>
    {games.iter().map(|g|game_form(Some(g))).collect_view()}{game_form(None)}</details>
    <details class="panel"><summary>"เพิ่มสินค้า"</summary>{product_form(Product{visible:true,..Default::default()},games)}</details>
    <section class="panel"><h2>"สินค้าทั้งหมด"</h2>
    {rows.into_iter().map(|p|view!{<a class="record" href=format!("/admin/products/{}",p.code)><b>{p.code.clone()}</b><span>{p.name}</span>
    <span>{if p.visible {catalog::status(&p.status)} else {"ซ่อน"}}</span>"แก้ไข →"</a>}).collect_view()}</section>
    </div>};
    Ok(page(&s, "จัดการร้าน", body, a.demo, true))
}

fn game_form(game: Option<&Game>) -> impl IntoView + use<> {
    view! {<form class="row" method="post" action="/admin/games">
    <input aria-label="รหัสหมวด" required name="slug" readonly=game.is_some() placeholder="รหัสหมวด เช่น rov" value=game.map(|g|g.slug.clone()).unwrap_or_default()/>
    <input aria-label="ชื่อเกม" name="name" required placeholder="ชื่อเกม" value=game.map(|g|g.name.clone()).unwrap_or_default()/>
    <label><input name="enabled" type="checkbox" checked=game.is_none_or(|g|g.enabled)/>" เปิดขาย"</label>
    <button>{if game.is_some(){"บันทึก"}else{"เพิ่มเกม"}}</button></form>}
}

fn product_form(p: Product, games: Vec<Game>) -> impl IntoView {
    let editing = !p.code.is_empty();
    view! {<form class="fields" method="post" action="/admin/products">
    <input type="hidden" name="editing" value=editing.to_string()/>
    <label>"รหัสสินค้า"<input required name="code" readonly=editing value=p.code maxlength="32"/></label>
    <label>"ชื่อสินค้า"<input required name="name" value=p.name maxlength="120"/></label>
    <label>"หมวดเกม"<select name="game" required>{games.into_iter().map(|g|{
    let selected=p.game==g.slug;
    view!{<option selected=selected value=g.slug>{g.name}</option>}
    }).collect_view()}</select></label>
    <label>"สถานะ"<select name="status">{["available","reserved","sold"].into_iter().map(|k|{
    let selected=p.status==k;
    view!{<option value=k selected=selected>{catalog::status(k)}</option>}
    }).collect_view()}</select></label>
    <label>"บาท (THB)"<input type="number" min="0" name="thb" value=p.thb.map(|n|n.to_string())/></label>
    <label>"กีบ (LAK)"<input type="number" min="0" name="lak" value=p.lak.map(|n|n.to_string())/></label>
    <label>"แรงก์"<input name="rank" value=p.rank/></label>
    <label>"ฮีโร่"<input name="heroes" type="number" min="0" required value=p.heroes/></label>
    <label>"สกิน"<input name="skins" type="number" min="0" required value=p.skins/></label>
    <label>"รายละเอียด"<textarea name="description" maxlength="2000">{p.description}</textarea></label>
    <label><input type="checkbox" name="visible" checked=p.visible/>" แสดงสินค้า"</label>
    <label><input type="checkbox" name="featured" checked=p.featured/>" สินค้าแนะนำ"</label>
    <button>"บันทึกสินค้า"</button></form>}
}

async fn edit(State(a): State<App>, Path(code): Path<String>) -> Web<Html<String>> {
    let s = catalog::settings(&a.db).await?;
    let p = sqlx::query_as::<_, Product>("SELECT * FROM products WHERE code=?")
        .bind(&code)
        .fetch_one(&a.db)
        .await?;
    let games = catalog::game_rows(&a.db, true).await?;
    let photos = sqlx::query_as::<_, (i64, String)>(
        "SELECT position, thumbnail FROM photos WHERE code=? ORDER BY position",
    )
    .bind(&code)
    .fetch_all(&a.db)
    .await?;
    let body = view! {<div class="wrap admin">
    <a href="/admin">"← จัดการร้าน"</a><section class="panel"><h1>"แก้ไขสินค้า"</h1>{product_form(p,games)}</section>
    <section class="panel"><h2>"รูปสินค้า"</h2><p>"รูปแรกเป็นภาพปก · JPG, PNG, WebP ไม่เกิน 3.5 MB ต่อรูป"</p>
    <div class="row">{photos.into_iter().map(|(pos,key)|view!{
    <form method="post" action=format!("/admin/remove/{code}/{pos}")>
    <img width="120" src=format!("/admin/media/{key}") alt="รูปสินค้า"/><button>"เอารูปออก"</button></form>
    }).collect_view()}</div>
    <form class="row" action=format!("/admin/photos/{code}") method="post" enctype="multipart/form-data">
    <input name="image" type="file" required accept="image/png,image/jpeg,image/webp"/><button>"เพิ่มรูป"</button></form>
    </section></div>};
    Ok(page(&s, "แก้ไขสินค้า", body, a.demo, true))
}

#[derive(Deserialize)]
struct SettingsForm {
    name: String,
    description: String,
    facebook: String,
    phone: String,
    hours: String,
    message: String,
    maintenance: Option<String>,
}
async fn save_settings(State(a): State<App>, Form(f): Form<SettingsForm>) -> Web<Redirect> {
    if f.name.trim().is_empty()
        || (!f.facebook.is_empty() && catalog::facebook_url(&f.facebook).is_none())
    {
        return Err(invalid());
    }
    sqlx::query("UPDATE settings SET name=?,description=?,facebook=?,phone=?,hours=?,message=?,maintenance=? WHERE id=1")
 .bind(f.name.trim()).bind(f.description).bind(f.facebook).bind(f.phone.trim()).bind(f.hours).bind(f.message).bind(f.maintenance.is_some()).execute(&a.db).await?;
    Ok(Redirect::to("/admin"))
}

#[derive(Deserialize)]
struct GameForm {
    slug: String,
    name: String,
    enabled: Option<String>,
}
async fn save_game(State(a): State<App>, Form(f): Form<GameForm>) -> Web<Redirect> {
    if !catalog::valid_id(&f.slug) || f.name.trim().is_empty() {
        return Err(invalid());
    }
    sqlx::query("INSERT INTO games(slug,name,enabled) VALUES (?,?,?) ON CONFLICT(slug) DO UPDATE SET name=excluded.name,enabled=excluded.enabled")
 .bind(f.slug).bind(f.name.trim()).bind(f.enabled.is_some()).execute(&a.db).await?;
    Ok(Redirect::to("/admin"))
}

#[derive(Deserialize)]
struct ProductForm {
    code: String,
    name: String,
    game: String,
    status: String,
    description: String,
    rank: String,
    thb: String,
    lak: String,
    heroes: i64,
    skins: i64,
    visible: Option<String>,
    featured: Option<String>,
    editing: bool,
}
async fn save_product(State(a): State<App>, Form(f): Form<ProductForm>) -> Web<Redirect> {
    let money = |v: &str| {
        if v.is_empty() {
            Ok(None)
        } else {
            v.parse::<i64>().map(Some).map_err(|_| invalid())
        }
    };
    if !catalog::valid_id(&f.code) || f.name.trim().is_empty() {
        return Err(invalid());
    }
    let sql = if f.editing {
        "UPDATE products SET name=?,game=?,status=?,description=?,rank=?,thb=?,lak=?,heroes=?,skins=?,visible=?,featured=? WHERE code=?"
    } else {
        "INSERT INTO products(name,game,status,description,rank,thb,lak,heroes,skins,visible,featured,code) VALUES(?,?,?,?,?,?,?,?,?,?,?,?)"
    };
    let result = sqlx::query(sql)
        .bind(f.name.trim())
        .bind(f.game)
        .bind(f.status)
        .bind(f.description)
        .bind(f.rank)
        .bind(money(&f.thb)?)
        .bind(money(&f.lak)?)
        .bind(f.heroes)
        .bind(f.skins)
        .bind(f.visible.is_some())
        .bind(f.featured.is_some())
        .bind(&f.code)
        .execute(&a.db)
        .await?;
    if result.rows_affected() != 1 {
        return Err(invalid());
    }
    Ok(Redirect::to(&format!("/admin/products/{}", f.code)))
}

async fn thumbnail(State(a): State<App>, Path(key): Path<String>) -> Web<impl IntoResponse> {
    sqlx::query("SELECT 1 FROM photos WHERE thumbnail=?")
        .bind(&key)
        .fetch_one(&a.db)
        .await?;
    let obj = a.media.get(&key.into()).await.map_err(internal)?;
    Ok((
        [(header::CONTENT_TYPE, "image/webp")],
        obj.bytes().await.map_err(internal)?,
    ))
}
async fn upload(
    State(a): State<App>,
    Path(code): Path<String>,
    mut data: Multipart,
) -> Web<Redirect> {
    sqlx::query("SELECT 1 FROM products WHERE code=?")
        .bind(&code)
        .fetch_one(&a.db)
        .await?;
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM photos WHERE code=?")
        .bind(&code)
        .fetch_one(&a.db)
        .await?;
    if count >= 5 {
        return Err(Error(StatusCode::BAD_REQUEST, "เพิ่มได้สูงสุด 5 รูปต่อสินค้า"));
    }
    let field = data
        .next_field()
        .await
        .map_err(|_| invalid())?
        .ok_or_else(invalid)?;
    let input = field.bytes().await.map_err(|_| invalid())?;
    if input.len() > 3_670_016 {
        return Err(invalid());
    }
    let (full, thumb) = media::upload(&a.media, input.to_vec(), true)
        .await
        .map_err(|_| {
            Error(
                StatusCode::UNPROCESSABLE_ENTITY,
                "บันทึกภาพไม่ได้ ตรวจสอบไฟล์และพื้นที่เก็บรูป",
            )
        })?;
    let saved=sqlx::query("INSERT INTO photos(code,position,image,thumbnail) SELECT ?1,COALESCE(MAX(position)+1,0),?2,?3 FROM photos WHERE code=?1 HAVING COUNT(*)<5")
 .bind(&code).bind(&full).bind(&thumb).execute(&a.db).await?;
    if saved.rows_affected() != 1 {
        // A concurrent upload may have filled the last slot.
        for key in Some(full).into_iter().chain(thumb) {
            let _ = a.media.delete(&key.into()).await;
        }
        return Err(invalid());
    }
    Ok(Redirect::to(&format!("/admin/products/{code}")))
}
async fn remove(State(a): State<App>, Path((code, pos)): Path<(String, i64)>) -> Web<Redirect> {
    if !catalog::valid_id(&code) {
        return Err(invalid());
    }
    sqlx::query("DELETE FROM photos WHERE code=? AND position=?")
        .bind(&code)
        .bind(pos)
        .execute(&a.db)
        .await?;
    Ok(Redirect::to(&format!("/admin/products/{code}")))
}
