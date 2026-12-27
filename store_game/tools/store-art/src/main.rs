//! Pre-render the static storefront artwork. No encoder runs on a page request.
use image::{imageops::FilterType, DynamicImage};
use std::{env, error::Error, fs, path::Path};

fn encode(source: &DynamicImage, path: &Path, width: u32) -> Result<(), Box<dyn Error>> {
    let rgb = source.resize(width.min(source.width()), u32::MAX, FilterType::Lanczos3).into_rgb8();
    let encoded = webp::Encoder::from_rgb(&rgb, rgb.width(), rgb.height()).encode(83.);
    fs::write(path, &*encoded)?;
    println!("{}: {}px, {} bytes", path.display(), rgb.width(), encoded.len());
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let source = env::args_os().nth(1).ok_or("Supply a 3:1 banner PNG or WebP")?;
    let banner = image::open(source)?;
    let dir = Path::new("public/art");
    fs::create_dir_all(dir)?;
    encode(&banner, &dir.join("banner.webp"), 1920)?;
    encode(&banner, &dir.join("banner-sm.webp"), 840)?;
    for key in ["knight", "runner", "mage", "soldier"] {
        let art = image::open(dir.join(format!("{key}.webp")))?;
        encode(&art, &dir.join(format!("{key}-sm.webp")), 360)?;
    }
    Ok(())
}
