//! Device Sync & P2P Mesh screens (D5 desktop & M5 mobile).

use crate::state::AppState;
use crate::theme::{ThemePalette, typography};

/// Desktop Device Sync & Mesh screen (D5).
pub fn show_desktop(ui: &mut egui::Ui, state: &mut AppState, palette: &ThemePalette) {
    ui.vertical(|ui| {
        ui.label(typography::page_title("设备同步与配对").color(palette.text_primary));
        ui.label(
            typography::body(format!(
                "当前设备: {} · 已配对 {} 台",
                state.mesh.current_device_name,
                state.mesh.devices.len()
            ))
            .color(palette.text_secondary),
        );
    });
}

/// Mobile Device Sync & Pairing screen (M5).
pub fn show_mobile(ui: &mut egui::Ui, state: &mut AppState, palette: &ThemePalette) {
    show_desktop(ui, state, palette);
}
