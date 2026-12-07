//! Global Quick Launcher overlay (D2 / Alt+Space / Ctrl+K).

use crate::state::AppState;
use crate::theme::{ThemePalette, typography};
use crate::widgets::card_frame;

/// Floating spotlight-style Quick Launcher overlay centered near the top of the viewport.
pub fn show_overlay(ctx: &egui::Context, state: &mut AppState, palette: &ThemePalette) {
    if !state.quick_launcher_open {
        return;
    }
    egui::Area::new(egui::Id::new("quick_launcher_overlay"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 96.0))
        .show(ctx, |ui| {
            card_frame(palette, 12.0).show(ui, |ui| {
                ui.set_width(560.0);
                ui.label(typography::section_title("快速启动器").color(palette.text_primary));
                ui.label(
                    typography::caption(format!("搜索词: {}", state.quick_launcher_query))
                        .color(palette.text_secondary),
                );
            });
        });
}
