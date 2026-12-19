use serde::Deserialize;

pub(crate) const BANNER_WIDTH: u32 = 1280;
pub(crate) const BANNER_HEIGHT: u32 = 720;
pub(crate) const THUMB_WIDTH_MIN: u32 = 64;
pub(crate) const THUMB_WIDTH_MAX: u32 = 1024;
pub(crate) const POSTER_FILES: &[&str] = &[
    "poster.jpg",
    "poster.jpeg",
    "poster.png",
    "poster.webp",
    "cover.jpg",
    "cover.jpeg",
    "cover.png",
    "cover.webp",
    "folder.jpg",
    "folder.jpeg",
    "folder.png",
    "folder.webp",
];
pub(crate) const BANNER_FILES: &[&str] = &[
    "banner.jpg",
    "banner.jpeg",
    "banner.png",
    "banner.webp",
    "backdrop.jpg",
    "backdrop.jpeg",
    "backdrop.png",
    "backdrop.webp",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Variant {
    Thumbnail,
    Banner,
}

impl Variant {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::Thumbnail => "thumbnail",
            Self::Banner => "banner",
        }
    }
}

#[derive(Deserialize)]
pub(crate) struct WidthQuery {
    pub(super) w: Option<String>,
}
