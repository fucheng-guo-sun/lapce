use floem::peniko::Color;
use lapce_agents::{Colors, Look};

use crate::config::{LapceConfig, color::LapceColor};

pub fn look_from(config: &LapceConfig, zoom: f64) -> Look {
    let font_family = &config.ui.font_family;
    Look {
        colors: match is_light(config) {
            true => Colors::LIGHT,
            false => Colors::DARK,
        },
        font_family: (!font_family.is_empty()).then(|| font_family.clone()),
        zoom,
    }
}

/// Whether the theme has dark text on a light ground.
fn is_light(config: &LapceConfig) -> bool {
    let sum = |color: Color| {
        let color = color.to_rgba8();
        u32::from(color.r) + u32::from(color.g) + u32::from(color.b)
    };
    sum(config.color(LapceColor::EDITOR_BACKGROUND))
        > sum(config.color(LapceColor::EDITOR_FOREGROUND))
}
