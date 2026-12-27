use crate::{
    App, Web, invalid,
    ui::{icon, page, shortcuts},
};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
};
use leptos::prelude::*;
use serde::Deserialize;
use sqlx::{FromRow, SqlitePool};

#[derive(FromRow, Default)]
pub struct Settings {
    pub name: String,
    pub description: String,
    pub phone: String,
    pub facebook: String,
    pub hours: String,
    pub maintenance: bool,
    pub message: String,
    pub logo: Option<String>,
    pub banner: Option<String>,
    pub sections: String,
}
#[derive(FromRow)]
pub struct Game {
    pub slug: String,
    pub name: String,
    pub image: Option<String>,
    pub enabled: bool,
    pub count: i64,
}
#[derive(FromRow, Default)]
pub struct Product {
    pub code: String,
    pub game: String,
    pub name: String,
    pub description: String,
    pub status: String,
    pub thb: Option<i64>,
    pub lak: Option<i64>,
    pub rank: String,
    pub heroes: i64,
    pub skins: i64,
    pub binding: String,
    pub visible: bool,
    pub featured: bool,
    #[sqlx(default)]
    pub cover: Option<String>,
}

pub async fn settings(db: &SqlitePool) -> Web<Settings> {
    Ok(sqlx::query_as("SELECT * FROM settings")
        .fetch_one(db)
        .await?)
}
pub async fn game_rows(db: &SqlitePool, all: bool) -> Web<Vec<Game>> {
    Ok(sqlx::query_as(
        "SELECT g.*,count(p.code) AS count FROM games g LEFT JOIN products p
 ON p.game=g.slug AND p.visible AND p.status='available' WHERE g.enabled OR ?
 GROUP BY g.slug ORDER BY g.position,g.name",
    )
    .bind(all)
    .fetch_all(db)
    .await?)
}

pub fn valid_id(v: &str) -> bool {
    !v.is_empty() && v.len() <= 80 && v.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
}
pub fn facebook_url(raw: &str) -> Option<String> {
    let url = url::Url::parse(raw).ok()?;
    (url.scheme() == "https"
        && matches!(
            url.host_str(),
            Some("facebook.com" | "www.facebook.com" | "m.me")
        ))
    .then(|| url.to_string())
}
fn wa(s: &Settings, code: &str) -> Option<String> {
    if s.phone.is_empty() {
        return None;
    }
    Some(format!(
        "https://wa.me/{}?text={}",
        s.phone,
        url::form_urlencoded::byte_serialize(format!("สนใจไอดีเกม {code}").as_bytes())
            .collect::<String>()
    ))
}
fn price(p: &Product) -> String {
    fn number(n: i64) -> String {
        let digits = n.to_string();
        digits
            .chars()
            .enumerate()
            .map(|(i, c)| {
                if i > 0 && (digits.len() - i) % 3 == 0 {
                    format!(",{c}")
                } else {
                    c.to_string()
                }
            })
            .collect()
    }
    [(p.thb, "THB"), (p.lak, "LAK")]
        .into_iter()
        .filter_map(|(n, c)| n.map(|n| format!("{} {c}", number(n))))
        .collect::<Vec<_>>()
        .join(" · ")
}
pub fn status(key: &str) -> &'static str {
    match key {
        "available" => "พร้อมขาย",
        "reserved" => "จองแล้ว",
        _ => "ขายแล้ว",
    }
}

fn artwork(slug: &str, photo: Option<&str>) -> (String, String) {
    if let Some(key) = photo {
        let url = format!("/media/{key}");
        return (url.clone(), url);
    }
    let art = match slug {
        "mobile-legends" => "knight",
        "free-fire" => "runner",
        "rov" => "mage",
        "pubg-mobile" => "soldier",
        _ => "banner",
    };
    (format!("/art/{art}.webp"), format!("/art/{art}-sm.webp"))
}
fn picture(pair: (String, String), alt: String) -> impl IntoView {
    view! {<picture><source media="(max-width:640px)" srcset=pair.1/><img src=pair.0 alt=alt loading="lazy"/></picture>}
}
fn tiles(games: Vec<Game>) -> impl IntoView {
    view! {<section class="store-shelf wrap"><h2 class="shelf-title">{icon("grid")}"เลือกตามเกม"</h2>
    <div class="games">{games.into_iter().map(|g|view!{
    <a class="game-tile" href=format!("/products?game={}",g.slug)>
    {picture(artwork(&g.slug,g.image.as_deref()),String::new())}
    <div><h3>{g.name}</h3><span>{format!("พร้อมขาย {} รายการ",g.count)}</span></div>{icon("arrow")}</a>
    }).collect_view()}</div></section>}
}
fn cards(items: Vec<Product>) -> impl IntoView {
    let empty = items.is_empty();
    view! {
    {empty.then(||view!{<p class="panel">"ยังไม่มีสินค้าในรายการนี้"</p>})}
    <ul class="products">{items.into_iter().map(|p|{
    let href=format!("/products/{}",p.code);
    let text=price(&p);
    let label=status(&p.status);
    view!{<li class="product-tile"><a href=href>
    <div class="cover">{picture(artwork(&p.game,p.cover.as_deref()),p.name.clone())}
    <span class=format!("badge {}",p.status)>{label}</span></div>
    <h3>{p.name}</h3><strong class="price">{text}</strong>
    <small>{p.code}" "{p.rank}</small><span class="order-link">{icon("cart")}"ดูรายละเอียด"</span></a></li>}
    }).collect_view()}</ul>}
}

type Page = Web<Html<String>>;
async fn public(a: &App) -> Web<Settings> {
    let s = settings(&a.db).await?;
    if s.maintenance {
        return Err(crate::Error(
            StatusCode::SERVICE_UNAVAILABLE,
            "เว็บไซต์กำลังปรับปรุง กรุณาลองใหม่อีกครั้ง",
        ));
    }
    Ok(s)
}
pub async fn home(State(a): State<App>) -> Web<Response> {
    let s = settings(&a.db).await?;
    if s.maintenance {
        let text = if s.message.is_empty() {
            "กรุณากลับมาใหม่ภายหลัง".to_string()
        } else {
            s.message.clone()
        };
        return Ok((StatusCode::SERVICE_UNAVAILABLE,page(&s,"กำลังปรับปรุง",view!{<section class="wrap panel"><h1>"เว็บไซต์กำลังปรับปรุง"</h1><p>{text}</p></section>},a.demo,false)).into_response());
    }
    let sections: serde_json::Value = serde_json::from_str(&s.sections).unwrap_or_default();
    let enabled = |key: &str| sections[key]["enabled"].as_bool() != Some(false);
    let games = game_rows(&a.db, false).await?;
    let items =
        sqlx::query_as::<_, Product>("SELECT * FROM catalog ORDER BY created DESC,code LIMIT 16")
            .fetch_all(&a.db)
            .await?;
    let featured = sqlx::query_as::<_, Product>(
        "SELECT * FROM catalog WHERE featured ORDER BY created DESC,code LIMIT 8",
    )
    .fetch_all(&a.db)
    .await?;
    let (banner, small) = artwork("", s.banner.as_deref());
    let title = sections["hero"]["title"]
        .as_str()
        .unwrap_or("ไอดีเกมพร้อมเล่น")
        .to_owned();
    let intro = sections["hero"]["subtitle"]
        .as_str()
        .unwrap_or(&s.description)
        .to_owned();
    let cta = sections["hero"]["cta_text"]
        .as_str()
        .unwrap_or("ดูไอดีทั้งหมด")
        .to_owned();
    let target = match sections["hero"]["cta_route"].as_str() {
        Some("games") => "/games",
        Some("contact") => "/contact",
        _ => "/products",
    };
    let body = view! {
    {enabled("hero").then(||view!{
    <section class="store-hero"><a href=target class:custom=s.banner.is_some()>
    <picture><source media="(max-width:640px)" srcset=small/><img src=banner alt="" fetchpriority="high"/></picture>
    <div class="hero-copy"><h1>{s.name.clone()}</h1><strong>{title}</strong><p>{intro}</p><span>{cta}{icon("arrow")}</span></div>
    </a></section>})}
    {enabled("navigation").then(shortcuts)}
    {(enabled("categories")&&!games.is_empty()).then(||tiles(games))}
    {(enabled("featured_products")&&!featured.is_empty()).then(||view!{<section class="wrap store-shelf"><h2 class="shelf-title">{icon("game")}"สินค้าแนะนำ"</h2>{cards(featured)}</section>})}
    {enabled("all_products").then(||view!{<section class="wrap store-shelf"><h2 class="shelf-title">{icon("cart")}"สินค้าใหม่"<a href="/products">"ดูทั้งหมด →"</a></h2>{cards(items)}</section>})}
    };
    Ok(page(&s, "หน้าหลัก", body, a.demo, false).into_response())
}
pub async fn games(State(a): State<App>) -> Page {
    let s = public(&a).await?;
    Ok(page(
        &s,
        "เกมทั้งหมด",
        tiles(game_rows(&a.db, false).await?),
        a.demo,
        false,
    ))
}
pub async fn category(Path(slug): Path<String>) -> Web<Redirect> {
    if !valid_id(&slug) {
        return Err(invalid());
    }
    Ok(Redirect::to(&format!("/products?game={slug}")))
}

#[derive(Default, Deserialize, serde::Serialize)]
#[serde(default)]
pub struct Filter {
    q: String,
    game: String,
    status: String,
    sort: String,
    currency: String,
    min: String,
    max: String,
    page: u32,
}
impl Filter {
    fn link(&self, n: u32) -> String {
        let mut query = url::form_urlencoded::Serializer::new(String::new());
        for (k, v) in [
            ("q", &self.q),
            ("game", &self.game),
            ("status", &self.status),
            ("sort", &self.sort),
            ("currency", &self.currency),
            ("min", &self.min),
            ("max", &self.max),
        ] {
            if !v.is_empty() {
                query.append_pair(k, v);
            }
        }
        format!(
            "/products?{}",
            query.append_pair("page", &n.to_string()).finish()
        )
    }
}
pub async fn list(State(a): State<App>, Query(f): Query<Filter>) -> Page {
    let s = public(&a).await?;
    let games = game_rows(&a.db, false).await?;
    if f.q.len() > 500 || f.page > 10000 {
        return Err(invalid());
    }
    let bound = |v: &str| {
        if v.is_empty() {
            Ok(None)
        } else {
            v.parse::<i64>().map(Some).map_err(|_| invalid())
        }
    };
    let column = if f.currency == "LAK" { "lak" } else { "thb" };
    let order = match f.sort.as_str() {
        "asc" => format!("{column} IS NULL,{column} ASC"),
        "desc" => format!("{column} DESC"),
        _ => "created DESC".into(),
    };
    let n = f.page.max(1);
    let sql = format!(
        "SELECT * FROM catalog WHERE (?1='' OR game=?1) AND (?2='' OR status=?2)
 AND instr(lower(code||' '||name||' '||game_name),lower(?3))>0
 AND (?4 IS NULL OR {column}>=?4) AND (?5 IS NULL OR {column}<=?5)
 ORDER BY {order},code LIMIT 17 OFFSET ?6"
    );
    let mut items = sqlx::query_as::<_, Product>(&sql)
        .bind(&f.game)
        .bind(&f.status)
        .bind(f.q.trim())
        .bind(bound(&f.min)?)
        .bind(bound(&f.max)?)
        .bind(16 * (n - 1))
        .fetch_all(&a.db)
        .await?;
    let more = items.len() > 16;
    items.truncate(16);
    let body = view! {<section class="wrap store-shelf"><h1>"ไอดีเกมทั้งหมด"</h1>
    <form class="filters panel" action="/products">
    <input type="search" id="q" name="q" aria-label="ค้นหา" placeholder="ค้นหาชื่อเกมหรือรหัส" value=f.q.clone()/>
    <select name="game" aria-label="เกม"><option value="">"ทุกเกม"</option>
    {games.into_iter().map(|g|view!{<option selected={g.slug==f.game} value=g.slug>{g.name}</option>}).collect_view()}</select>
    <select name="status" aria-label="สถานะ"><option value="">"ทุกสถานะ"</option>
    {["available","reserved","sold"].into_iter().map(|k|view!{<option value=k selected={k==f.status}>{status(k)}</option>}).collect_view()}</select>
    <select name="sort" aria-label="จัดเรียง"><option value="">"ใหม่ล่าสุด"</option><option value="asc" selected={f.sort=="asc"}>"ราคาต่ำไปสูง"</option><option value="desc" selected={f.sort=="desc"}>"ราคาสูงไปต่ำ"</option></select>
    <select name="currency" aria-label="สกุลเงิน"><option>"THB"</option><option selected={f.currency=="LAK"}>"LAK"</option></select>
    <input type="number" min="0" name="min" placeholder="ราคาต่ำสุด" aria-label="ราคาต่ำสุด" value=f.min.clone()/>
    <input type="number" min="0" name="max" placeholder="ราคาสูงสุด" aria-label="ราคาสูงสุด" value=f.max.clone()/>
    <button>"ค้นหา"</button><a href="/products">"ล้างตัวกรอง"</a></form>
    {cards(items)}
    <div class="row">{(n>1).then(||view!{<a class="btn" href=f.link(n-1)>"ก่อนหน้า"</a>})}
    {more.then(||view!{<a class="btn" href=f.link(n+1)>"ถัดไป"</a>})}</div>
    </section>};
    Ok(page(&s, "สินค้าทั้งหมด", body, a.demo, false))
}
pub async fn detail(State(a): State<App>, Path(code): Path<String>) -> Page {
    let s = public(&a).await?;
    let p = sqlx::query_as::<_, Product>("SELECT * FROM catalog WHERE code=?")
        .bind(&code)
        .fetch_one(&a.db)
        .await?;
    let images =
        sqlx::query_scalar::<_, String>("SELECT image FROM photos WHERE code=? ORDER BY position")
            .bind(&code)
            .fetch_all(&a.db)
            .await?;
    let gallery = if images.is_empty() {
        vec![artwork(&p.game, None)]
    } else {
        images.into_iter().map(|k| artwork("", Some(&k))).collect()
    };
    let name = p.name.clone();
    let text = price(&p);
    let link = wa(&s, &p.code).filter(|_| !a.demo && p.status == "available");
    let binding = match p.binding.as_str() {
        "bound" => "ผูกบัญชีแล้ว",
        "unbound" => "ยังไม่ได้ผูกบัญชี",
        _ => "",
    };
    let body = view! {<section class="wrap panel details">
    <div class="gallery">{gallery.into_iter().map(|pair|view!{<a href=pair.0.clone()>{picture(pair.clone(),name.clone())}</a>}).collect_view()}</div>
    <div><a href=format!("/products?game={}",p.game)>"← กลับไปเลือกสินค้า"</a>
    <h1>{p.name}</h1><strong class="price">{text}</strong>
    <p>{status(&p.status)}" · รหัสสินค้า "<code>{p.code}</code></p><p>{p.rank}" "{binding}</p>
    <p>{format!("ฮีโร่ {} · สกิน {}",p.heroes,p.skins)}</p>
    <p class="description">{p.description}</p>
    {link.map(|url|view!{<a class="order-link" href=url>"ทักร้านผ่าน WhatsApp"</a>})}
    <a href="/contact">"ติดต่อร้าน"</a></div></section>};
    Ok(page(&s, &name, body, a.demo, false))
}
pub async fn contact(State(a): State<App>) -> Page {
    let s = public(&a).await?;
    let body = view! {<section class="wrap panel"><h1>"ติดต่อร้าน"</h1><p>{s.name.clone()}</p><p>{s.hours.clone()}</p>
    <div class="row">{facebook_url(&s.facebook).map(|url|view!{<a class="btn" href=url>"Facebook"</a>})}
    {(!a.demo&&!s.phone.is_empty()).then(||view!{<a class="btn" href=format!("https://wa.me/{}",s.phone)>"WhatsApp"</a>})}</div></section>};
    Ok(page(&s, "ติดต่อร้าน", body, a.demo, false))
}
