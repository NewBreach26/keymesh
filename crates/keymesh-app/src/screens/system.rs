//! System screens: Master Password Lock (D6a), Settings (D6b), and Tray Standby Preview.

use crate::state::{AppState, SettingsSection};
use crate::theme::{ThemePalette, typography};
use crate::widgets::render_design_system_showcase;

/// Master password lock & first-run onboarding screen (D6a).
pub fn show_lock_screen(ui: &mut egui::Ui, state: &mut AppState, palette: &ThemePalette) {
    ui.vertical_centered(|ui| {
        ui.add_space(64.0);
        ui.label(typography::display_lg("KeyMesh 已锁定").color(palette.text_primary));
        if let Some(err) = &state.lock_error {
            ui.label(typography::caption(err).color(palette.danger));
        }
    });
}

/// Settings screen (D6b), including the live Design System showcase section.
pub fn show_settings(ui: &mut egui::Ui, state: &mut AppState, palette: &ThemePalette) {
    if state.settings_section == SettingsSection::AboutDesignSystem {
        egui::ScrollArea::vertical().show(ui, |ui| {
            render_design_system_showcase(ui, palette);
        });
        return;
    }
    ui.vertical(|ui| {
        ui.label(
            typography::page_title(state.settings_section.label_zh()).color(palette.text_primary),
        );
    });
}

/// Simulated Windows desktop tray standby preview (`tray-1` and `tray-2`).
pub fn show_tray_standby_preview(ui: &mut egui::Ui, state: &mut AppState, palette: &ThemePalette) {
    ui.vertical_centered(|ui| {
        ui.add_space(48.0);
        ui.label(typography::page_title("系统托盘待机预览").color(palette.text_primary));
        ui.label(
            typography::caption(format!("变体: {:?}", state.settings.tray_preview_variant))
                .color(palette.text_secondary),
        );
    });
}
