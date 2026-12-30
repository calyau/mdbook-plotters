//! Rasterize the already outlined, local SVG for EPUB.
use anyhow::{Context, Result, ensure};
use resvg::{tiny_skia, usvg};

const MAX_PIXELS: u64 = 64_000_000;

pub(crate) fn png(svg: &str, width: u32, height: u32, scale: u32) -> Result<Vec<u8>> {
    let w = width.checked_mul(scale).context("PNG width overflow")?;
    let h = height.checked_mul(scale).context("PNG height overflow")?;
    ensure!(
        u64::from(w) * u64::from(h) <= MAX_PIXELS,
        "PNG exceeds {MAX_PIXELS} pixels"
    );
    let tree =
        usvg::Tree::from_str(svg, &usvg::Options::default()).context("parse outlined SVG")?;
    ensure!(
        tree.size().width() == width as f32 && tree.size().height() == height as f32,
        "SVG dimensions disagree with measured layout"
    );
    let mut pixmap = tiny_skia::Pixmap::new(w, h).context("allocate PNG pixmap")?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale as f32, scale as f32),
        &mut pixmap.as_mut(),
    );
    pixmap.encode_png().context("encode PNG")
}
