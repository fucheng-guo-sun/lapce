use lapce_agents::{Icons, Look};

use crate::config::{LapceConfig, color::LapceColor, icon::LapceIcons};

pub fn look_from(config: &LapceConfig) -> Look {
    let font_family = &config.ui.font_family;
    Look {
        text: config.color(LapceColor::PANEL_FOREGROUND),
        dim: config.color(LapceColor::PANEL_FOREGROUND_DIM),
        icon: config.color(LapceColor::LAPCE_ICON_ACTIVE),
        frame: config.color(LapceColor::PANEL_BACKGROUND),
        page: config.color(LapceColor::EDITOR_BACKGROUND),
        line: config.color(LapceColor::LAPCE_BORDER),
        chosen: config.color(LapceColor::PANEL_CURRENT_BACKGROUND),
        hovered: config.color(LapceColor::PANEL_HOVERED_BACKGROUND),
        pressed: config.color(LapceColor::PANEL_HOVERED_ACTIVE_BACKGROUND),
        focus: config.color(LapceColor::EDITOR_FOCUS),
        dragged: config.color(LapceColor::EDITOR_CARET),
        tip: config.color(LapceColor::TOOLTIP_BACKGROUND),
        tip_text: config.color(LapceColor::TOOLTIP_FOREGROUND),
        font_family: (!font_family.is_empty()).then(|| font_family.clone()),
        icons: Icons {
            sidebar: config.ui_svg(LapceIcons::SIDEBAR_LEFT),
            sidebar_folded: config.ui_svg(LapceIcons::SIDEBAR_LEFT_OFF),
            overview: config.ui_svg(LapceIcons::AGENTS_OVERVIEW),
            pull_requests: config.ui_svg(LapceIcons::PULL_REQUEST),
            reviews: config.ui_svg(LapceIcons::REVIEW),
        },
    }
}
