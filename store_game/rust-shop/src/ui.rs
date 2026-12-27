use crate::{App, catalog::Settings};
use axum::{Router, http::header, response::Html, routing::get};
use leptos::prelude::*;

pub fn assets() -> Router<App> {
    let mut router = Router::new();
    macro_rules! asset {
        ($path:expr,$kind:expr,$src:expr) => {
            router = router.route(
                $path,
                get(async || {
                    (
                        [
                            (header::CONTENT_TYPE, $kind),
                            (header::CACHE_CONTROL, "public,max-age=86400"),
                        ],
                        include_bytes!($src).as_slice(),
                    )
                }),
            );
        };
    }
    macro_rules! art {
 ($($file:literal),*)=>{$(asset!(concat!("/art/",$file,".webp"),"image/webp",concat!("../../public/art/",$file,".webp"));) *};
 }
    art!(
        "banner",
        "banner-sm",
        "jetez",
        "knight",
        "mage",
        "runner",
        "soldier",
        "knight-sm",
        "mage-sm",
        "runner-sm",
        "soldier-sm"
    );
    asset!(
        "/art/edge.svg",
        "image/svg+xml",
        "../../public/art/edge.svg"
    );
    asset!(
        "/thai.woff2",
        "font/woff2",
        "../../src/assets/fonts/NotoSansThai-Variable-thai.woff2"
    );
    asset!(
        "/store.css",
        "text/css; charset=utf-8",
        "../../src/app/(public)/store.css"
    );
    asset!("/shop.css", "text/css; charset=utf-8", "shop.css");
    router
}

pub fn icon(key: &str) -> impl IntoView {
    let d = match key {
        "game" => {
            "M7 6h10q3 0 4 5l1 6q0 4-4 1l-3-3H9l-3 3q-4 3-4-1l1-6q1-5 4-5 M6 11h4M8 9v4M15 11h.1M18 9h.1"
        }
        "cart" => {
            "M2 3h3l3 13h11l3-10H6 M10 20a1 1 0 1 1-2 0 1 1 0 1 1 2 0 M20 20a1 1 0 1 1-2 0 1 1 0 1 1 2 0"
        }
        "guide" => "M12 6Q7 3 2 5v14q5-2 10 1 5-3 10-1V5q-5-2-10 1v14",
        "chat" => "M4 17a9 9 0 1 1 4 3l-6 2z",
        "home" => "M3 10l9-8 9 8v11h-6v-7H9v7H3z",
        "search" => "M16 16l6 6 M18 10a8 8 0 1 1-16 0 8 8 0 1 1 16 0",
        "arrow" => "M4 12h16m-6-6 6 6-6 6",
        _ => "M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z",
    };
    view! {<svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d=d/></svg>}
}

pub fn page(
    s: &Settings,
    title: &str,
    body: impl IntoView,
    demo: bool,
    admin: bool,
) -> Html<String> {
    let name = s.name.clone();
    let logo = s
        .logo
        .as_ref()
        .map(|k| format!("/media/{k}"))
        .unwrap_or("/art/jetez.webp".into());
    let nav = || {
        [
            ("/", "home", "หน้าหลัก"),
            ("/games", "game", "เกมทั้งหมด"),
            ("/products", "cart", "ไอดีเกมทั้งหมด"),
            ("/contact", "chat", "ติดต่อร้าน"),
        ]
        .into_iter()
        .map(|(href, i, t)| view! {<a href=href>{icon(i)}{t}</a>})
        .collect_view()
    };
    let doc = view! {
    <html lang="th"><head>
    <meta charset="utf-8"/><meta name="viewport" content="width=device-width,initial-scale=1"/>
    <title>{format!("{title} | {name}")}</title>
    <meta name="description" content=s.description.clone()/>
    {(demo||admin||s.maintenance).then(||view!{<meta name="robots" content="noindex,nofollow"/>})}
    <link rel="icon" href=logo.clone()/><link rel="stylesheet" href="/store.css"/><link rel="stylesheet" href="/shop.css"/>
    </head>
    <body class="storefront" data-blue="true" data-violet="true">
    <header class="store-header"><div>
    <a class="brand" href="/"><img src=logo width="42" height="42" alt=""/><span>{name.clone()}</span></a>
    <nav>{nav()}</nav>
    <a class="search" aria-label="ค้นหาสินค้า" href="/products#q">{icon("search")}<span>"ค้นหาสินค้า"</span></a>
    <details class="mobile"><summary aria-label="เปิดเมนู">"☰"</summary><nav>{nav()}</nav></details>
    </div></header>
    {demo.then(||view!{<aside class="demo">"ร้านตัวอย่าง · ข้อมูลจำลอง ไม่มีการสั่งซื้อจริง"</aside>})}
    <main id="main">{body}</main>
    <footer class="store-footer"><div class="wrap">
    <strong>{name}</strong><span>{s.hours.clone()}</span>
    <a href="/contact">"ติดต่อร้าน"</a><a href="/products">"สินค้าทั้งหมด"</a>
    </div></footer>
    </body></html>};
    Html(format!("<!doctype html>{}", doc.to_html()))
}

pub fn shortcuts() -> impl IntoView {
    let links = [
        ("/games", "game", "เลือกเกม"),
        ("/products", "cart", "สินค้าทั้งหมด"),
        ("#guide", "guide", "วิธีการสั่งซื้อ"),
        ("/contact", "chat", "ติดต่อร้าน"),
    ];
    view! {
    <nav class="shortcuts">{links.into_iter().map(|(href,i,text)|view!{<a href=href>{icon(i)}<span>{text}<b>"กดเลย!"</b></span></a>}).collect_view()}</nav>
    <div id="guide" class="overlay">
    <section class="shop-guide" role="dialog" aria-label="วิธีการสั่งซื้อ">
    <a class="guide-close" href="#main" aria-label="ปิด">"×"</a>
    <div>{icon("guide")}<h2>"วิธีการสั่งซื้อ"</h2>
    <p>"1. เลือกเกมและเปิดดูรายละเอียดไอดี"</p>
    <p>"2. ตรวจสอบราคาและสถานะ จากนั้นส่งรหัสสินค้าให้ร้านผ่าน WhatsApp เพื่อยืนยันก่อนชำระเงิน"</p></div>
    <a class="btn" href="/products">"เลือกไอดีเกม"</a>
    </section></div>
    }
}
