//! Rasterise the app's `assets/brand/logo.svg` into
//! `assets/windows/hackernewt.ico` (16–256 px, PNG-compressed entries) and
//! `hackernewt-256.png`, which the macOS and Linux packages also use.
//! Run after changing the logo: `cargo run -p make-icon`
//!
//! A crate of its own rather than an example of `hackernewt`, so the app
//! carries no dev-dependency that only this tool uses.

use std::path::Path;

use resvg::{tiny_skia, usvg};

const SIZES: [u32; 8] = [16, 20, 24, 32, 40, 48, 64, 256];

fn render(tree: &usvg::Tree, size: u32) -> Vec<u8> {
    let mut pixmap = tiny_skia::Pixmap::new(size, size).expect("non-zero size");
    let scale = size as f32 / tree.size().width();
    resvg::render(tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    pixmap.encode_png().expect("png encoding")
}

/// ICONDIR + one ICONDIRENTRY per image, then the PNG payloads.
fn ico(images: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&[0, 0, 1, 0]);
    out.extend_from_slice(&(images.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * images.len() as u32;
    for (size, png) in images {
        let dim = if *size >= 256 { 0 } else { *size as u8 };
        out.extend_from_slice(&[dim, dim, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(png.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += png.len() as u32;
    }
    for (_, png) in images {
        out.extend_from_slice(png);
    }
    out
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../hackernewt/assets");
    let svg = std::fs::read(root.join("brand/logo.svg")).expect("logo.svg");
    let tree = usvg::Tree::from_data(&svg, &usvg::Options::default()).expect("valid svg");
    let images: Vec<(u32, Vec<u8>)> = SIZES.iter().map(|&s| (s, render(&tree, s))).collect();
    let target = root.join("windows/hackernewt.ico");
    std::fs::write(&target, ico(&images)).expect("write ico");
    std::fs::write(root.join("windows/hackernewt-256.png"), &images.last().expect("sizes").1).expect("write png");
    println!("wrote {}", target.display());
}
