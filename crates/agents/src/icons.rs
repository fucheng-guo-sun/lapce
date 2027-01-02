//! From Lucide 1.98.0, with its licence beside them, each as the text of its SVG.

macro_rules! icon {
    ($name:literal) => {
        include_str!(concat!("../icons/", $name, ".svg"))
    };
}

pub const SIDEBAR: &str = icon!("panel-left");
pub const MINIMIZE: &str = icon!("minus");
pub const MAXIMIZE: &str = icon!("square");
pub const CLOSE: &str = icon!("x");
pub const OVERVIEW: &str = icon!("house");
pub const PULL_REQUESTS: &str = icon!("git-pull-request");
pub const REVIEWS: &str = icon!("eye");

pub const LOGO: &str = include_str!("../../../icons/lapce/lapce_logo.svg");
