//! Vault screens (D1 desktop 3-pane vault & M1/M2 mobile vault).

use crate::state::AppState;
use crate::theme::{ThemePalette, typography};

/// Desktop 3-pane Vault screen (D1).
pub fn show_desktop(ui: &mut egui::Ui, state: &mut AppState, palette: &ThemePalette) {
    ui.vertical(|ui| {
        ui.label(typography::page_title("密码保险库").color(palette.text_primary));
        ui.label(
            typography::body(format!("共 {} 条记录", state.vault.count_total()))
                .color(palette.text_secondary),
        );
    });
}

/// Mobile Vault screen (M1 list + M2 record detail & password generator).
pub fn show_mobile(ui: &mut egui::Ui, state: &mut AppState, palette: &ThemePalette) {
    ui.vertical(|ui| {
        ui.label(typography::page_title("密码保险库").color(palette.text_primary));
        ui.label(
            typography::caption(format!(
                "共 {} 条记录 · 详情打开: {}",
                state.vault.count_total(),
                state.mobile_vault_detail_open
            ))
            .color(palette.text_secondary),
        );
    });
}
