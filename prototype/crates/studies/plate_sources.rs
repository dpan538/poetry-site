use image::{
    ImageResult,
    imageops::{FilterType, crop_imm, resize},
};
use std::path::Path;

enum Overlay {
    Photo(&'static str),
    Sprite(&'static str, u32, u32),
}

pub(crate) struct PlateSource {
    pub(crate) slug: &'static str,
    photo: &'static str,
    overlay: Option<Overlay>,
}

impl PlateSource {
    const fn new(slug: &'static str, photo: &'static str, overlay: Option<Overlay>) -> Self {
        Self {
            slug,
            photo,
            overlay,
        }
    }

    pub(crate) fn pixels(&self, sources: &Path) -> ImageResult<Vec<u8>> {
        let mut pixels = photo(sources, self.photo)?;
        match self.overlay {
            Some(Overlay::Photo(name)) => pixels.extend(photo(sources, name)?),
            Some(Overlay::Sprite(name, width, height)) => {
                pixels.extend(sprite(sources, name, width, height)?);
            }
            None => {}
        }
        Ok(pixels)
    }
}

pub(crate) const SOURCES: &[PlateSource] = &[
    PlateSource::new("shadow", "shadow-landing", None),
    PlateSource::new(
        "thermos",
        "thermos-table",
        Some(Overlay::Sprite("thermos-bottle", 80, 241)),
    ),
    PlateSource::new("manifesto", "manifesto-crt", None),
    PlateSource::new("the-white-tree", "white-tree-trunk", None),
    PlateSource::new(
        "dancing-children",
        "dancing-facade",
        Some(Overlay::Photo("dancing-mural")),
    ),
    PlateSource::new(
        "feather",
        "feather-ground",
        Some(Overlay::Sprite("feather-cutout", 128, 76)),
    ),
    PlateSource::new("black-paint", "black-paint-canvas", None),
    PlateSource::new("boring-clouds", "boring-clouds-distance", None),
    PlateSource::new("umbrella", "umbrella-cafe", None),
    PlateSource::new("cottage", "cottage-afternoon", None),
];

fn photo(sources: &Path, name: &str) -> ImageResult<Vec<u8>> {
    let source = image::open(sources.join(format!("{name}.png")))?.into_rgb8();
    let height = source.height();
    let width = (height * 17 / 10).min(source.width());
    let left = (source.width() - width) / 2;
    let crop = crop_imm(&source, left, 0, width, height).to_image();
    Ok(resize(&crop, 340, 200, FilterType::Triangle).into_raw())
}

fn sprite(sources: &Path, name: &str, width: u32, height: u32) -> ImageResult<Vec<u8>> {
    let source = image::open(sources.join(format!("{name}.png")))?.into_rgba8();
    let (mut left, mut top, mut right, mut bottom) = (source.width(), source.height(), 0, 0);
    for (x, y, pixel) in source.enumerate_pixels() {
        if pixel.0[3] > 32 {
            left = left.min(x);
            top = top.min(y);
            right = right.max(x + 1);
            bottom = bottom.max(y + 1);
        }
    }
    if left >= right || top >= bottom {
        return Err(std::io::Error::other(format!("{name} has no opaque pixels")).into());
    }
    let crop = crop_imm(&source, left, top, right - left, bottom - top).to_image();
    Ok(resize(&crop, width, height, FilterType::Triangle).into_raw())
}
