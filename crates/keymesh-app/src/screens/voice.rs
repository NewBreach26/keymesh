//! E2E Encrypted Voice Call screens & overlays (D4 desktop, top pill, incoming bar, mobile call).

use keymesh_net::{ActiveCallViewMode, CallPhase};

use crate::state::AppState;
use crate::theme::{ThemePalette, typography};
use crate::widgets::card_frame;

/// Full-panel E2E Voice Call view (D4) shown when a call is Outgoing or Active (`FullPanel`).
pub fn show_call_panel(ui: &mut egui::Ui, state: &mut AppState, palette: &ThemePalette) {
    ui.vertical_centered(|ui| {
        ui.label(typography::page_title("端到端加密语音通话").color(palette.text_primary));
        if let Some(timer) = state.voice.timer_label() {
            ui.label(typography::mono_code(timer).color(palette.security));
        }
    });
}

/// Minimized floating top pill shown across screens when call is in `MinimizedTopPill` mode.
pub fn show_top_minimized_pill(ctx: &egui::Context, state: &mut AppState, palette: &ThemePalette) {
    let CallPhase::Active {
        peer_name,
        view_mode: ActiveCallViewMode::MinimizedTopPill,
        ..
    } = &state.voice.phase
    else {
        return;
    };
    let peer_name = peer_name.clone();
    let timer = state.voice.timer_label().unwrap_or_else(|| "00:00:00".into());

    egui::Area::new(egui::Id::new("voice_top_minimized_pill"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 12.0))
        .show(ctx, |ui| {
            card_frame(palette, 999.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(typography::label(peer_name).color(palette.text_primary));
                    ui.label(typography::mono_sm(timer).color(palette.security));
                });
            });
        });
}

/// Top-right incoming call notification overlay when `voice.phase` is `CallPhase::Incoming`.
pub fn show_incoming_overlay(ctx: &egui::Context, state: &mut AppState, palette: &ThemePalette) {
    let CallPhase::Incoming { peer_name, .. } = &state.voice.phase else {
        return;
    };
    let peer_name = peer_name.clone();

    egui::Area::new(egui::Id::new("voice_incoming_overlay"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-16.0, 16.0))
        .show(ctx, |ui| {
            card_frame(palette, 12.0).show(ui, |ui| {
                ui.label(
                    typography::section_title(format!("来电 · {}", peer_name))
                        .color(palette.text_primary),
                );
            });
        });
}

/// Mobile active / incoming voice call view.
pub fn show_mobile_call(ui: &mut egui::Ui, state: &mut AppState, palette: &ThemePalette) {
    show_call_panel(ui, state, palette);
}
