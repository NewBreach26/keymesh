//! P2P Encrypted Messenger screens (D3 desktop 2-pane & M3/M4 mobile).

use crate::state::AppState;
use crate::theme::{ThemePalette, typography};

/// Desktop 2-pane P2P Messenger screen (D3).
pub fn show_desktop(ui: &mut egui::Ui, state: &mut AppState, palette: &ThemePalette) {
    ui.vertical(|ui| {
        ui.label(typography::page_title("P2P 加密通讯").color(palette.text_primary));
        ui.label(
            typography::body(format!(
                "好友 {} 位 · 未读 {}",
                state.messenger.friends.len(),
                state.messenger.total_unread()
            ))
            .color(palette.text_secondary),
        );
    });
}

/// Mobile P2P Messenger screen (M3 contact list + M4 chat detail).
pub fn show_mobile(ui: &mut egui::Ui, state: &mut AppState, palette: &ThemePalette) {
    ui.vertical(|ui| {
        ui.label(typography::page_title("P2P 加密通讯").color(palette.text_primary));
        ui.label(
            typography::caption(format!("会话打开: {}", state.mobile_chat_open))
                .color(palette.text_secondary),
        );
    });
}
