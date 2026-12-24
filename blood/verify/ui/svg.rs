//! Run the pinned Bevy SVG layout, raster and edge bleed on real documents.
#![allow(dead_code)]
use glam::{Affine2, Mat2, UVec2, Vec2};
use resvg::{tiny_skia, usvg};
use std::{io::{self, Write}, sync::Arc};

#[derive(Debug)]
pub enum SvgError {
    InvalidSize(SvgRasterSize),
    Allocation { width: u32, height: u32 },
    NotFound(String),
}
include!("../../.blood/reference/svg.rs");

fn parse(bytes: &[u8]) -> Svg {
    Svg { tree: Arc::new(usvg::Tree::from_data(bytes, &usvg::Options::default()).unwrap()) }
}

fn main() -> io::Result<()> {
    let mut output = io::stdout().lock();
    let svg = parse(br#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="20"><rect width="10" height="10" fill="red"/></svg>"#);
    for width in 1..=128 {
        let layout = svg.raster_layout(&SvgSelector::Document, SvgRasterSize::Width(width)).unwrap();
        output.write_all(&layout.width.to_le_bytes())?;
        output.write_all(&layout.height.to_le_bytes())?;
        for v in layout.transform.to_cols_array() {
            output.write_all(&v.to_le_bytes())?;
        }
    }
    for width in [2, 4, 8, 10, 16, 24, 32] {
        let layout = svg.raster_layout(&SvgSelector::Document, SvgRasterSize::Width(width)).unwrap();
        output.write_all(&svg.rasterize(&layout).unwrap().data)?;
    }
    for name in ["chevron-right", "chevron-down", "grip-vertical", "x"] {
        let svg = parse(&std::fs::read(format!("../crates/bevy_feathers/src/assets/icons/{name}.svg"))?);
        for height in [14, 21, 28, 32] {
            let layout = svg.raster_layout(&SvgSelector::Document, SvgRasterSize::Height(height)).unwrap();
            output.write_all(&svg.rasterize(&layout).unwrap().data)?;
        }
    }
    for name in ["filter", "eye", "eye-closed"] {
        let svg = parse(&std::fs::read(format!("../crates/bevy_inspector/src/assets/icons/{name}.svg"))?);
        for height in [16, 28, 32, 64] {
            let layout = svg.raster_layout(&SvgSelector::Document, SvgRasterSize::Height(height)).unwrap();
            output.write_all(&svg.rasterize(&layout).unwrap().data)?;
        }
    }
    Ok(())
}
