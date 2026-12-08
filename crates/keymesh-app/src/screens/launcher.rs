//! Global Quick Launcher overlay (D2: `Alt+Space` / `Ctrl+K`).
//!
//! Faithfully implements `quick_launcher/code.html` (Dark) and `light_6/code.html` (Light):
//! - Dimmed backdrop (zero glassmorphism/blur) — clicking outside or pressing `Esc` closes
//! - Centered 620px modal (`12px` radius, 1px `border_strong`, `palette.surface` fill)
//! - Locked state: compact single-line master password quick-unlock that switches in-place to search
//! - Unlocked state: 52px search header with auto-focus + `ESC` pill, top 6 fuzzy-filtered rows
//!   with keyboard nav (`↑`/`↓`, `Enter`, `Ctrl+U`, `Ctrl+C`) and inline action buttons on the
//!   selected row, plus 34px shortcut hint footer (`+ 新建记录` | `打开主窗口`).

use egui::{
    Align, Align2, Area, Color32, CornerRadius, Frame, Id, Key, Layout, Margin, Modifiers, Order,
    Rect, RichText, Sense, Shadow, Stroke, StrokeKind, TextEdit, Ui, Vec2, pos2, vec2,
};
use keymesh_core::{VaultFilter, VaultRecord};

use crate::icons::{IconKind, icon_button_sized, paint_icon};
use crate::screens::vault::new_blank_record;
use crate::state::{AppState, NavTab, badge_tone_to_avatar_tone};
use crate::theme::{ThemePalette, radius, typography};
use crate::widgets::{divider, initial_avatar, primary_button, shortcut_pill};

/// Resolve the first display character for a record avatar badge.
fn record_badge_char(rec: &VaultRecord) -> char {
    rec.badge_char
        .chars()
        .next()
        .or_else(|| rec.title.trim().chars().next())
        .unwrap_or('K')
}

/// Floating spotlight-style Quick Launcher overlay (`D2`).
pub fn show_overlay(ctx: &egui::Context, state: &mut AppState, palette: &ThemePalette) {
    if !state.quick_launcher_open {
        return;
    }

    // Fallback Escape close (covers locked state too)
    if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        state.quick_launcher_open = false;
        return;
    }

    // 1. Full-viewport dimmed backdrop (zero blur, clicking outside closes launcher)
    let screen_rect = ctx.content_rect();
    let mut backdrop_clicked = false;
    Area::new(Id::new("quick_launcher_backdrop"))
        .order(Order::Foreground)
        .fixed_pos(screen_rect.min)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen_rect.size(), Sense::click());
            let alpha = if palette.is_dark { 150 } else { 90 };
            ui.painter()
                .rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(alpha));
            if resp.clicked() {
                backdrop_clicked = true;
            }
        });

    if backdrop_clicked {
        state.quick_launcher_open = false;
        return;
    }

    // 2. Centered 620px Quick Launcher Modal
    let modal_w = (screen_rect.width() - 32.0).clamp(320.0, 620.0);

    Area::new(Id::new("quick_launcher_overlay"))
        .order(Order::Foreground)
        .anchor(Align2::CENTER_CENTER, vec2(0.0, -24.0))
        .show(ctx, |ui| {
            Frame::new()
                .fill(palette.surface)
                .stroke(palette.stroke_strong())
                .corner_radius(radius::lg())
                .shadow(Shadow::NONE)
                .inner_margin(Margin::ZERO)
                .show(ui, |ui| {
                    ui.set_width(modal_w);
                    ui.spacing_mut().item_spacing = Vec2::ZERO;

                    if state.locked {
                        show_locked_quick_unlock(ctx, ui, state, palette);
                    } else {
                        show_unlocked_launcher(ctx, ui, state, palette);
                    }
                });
        });
}

/// Compact single-line master password quick-unlock inside the launcher modal.
fn show_locked_quick_unlock(
    ctx: &egui::Context,
    ui: &mut Ui,
    state: &mut AppState,
    palette: &ThemePalette,
) {
    let mut attempt_unlock = false;

    // 52px header
    Frame::new()
        .fill(palette.surface)
        .inner_margin(Margin::symmetric(16, 10))
        .show(ui, |ui| {
            ui.set_min_height(32.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let (ir, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                paint_icon(ui.painter(), ir, IconKind::Lock, palette.warning);

                let input_w = (ui.available_width() - 180.0).max(120.0);
                let resp = ui.add_sized(
                    vec2(input_w, 26.0),
                    TextEdit::singleline(&mut state.lock_input)
                        .password(!state.lock_show_password)
                        .frame(false)
                        .font(typography::font_section_title())
                        .text_color(palette.text_primary)
                        .hint_text(
                            RichText::new("保险库已锁定 · 输入主密码快速解锁...")
                                .font(typography::font_section_title())
                                .color(palette.text_secondary),
                        ),
                );
                if !ctx.memory(|m| m.has_focus(resp.id)) {
                    resp.request_focus();
                }
                if resp.lost_focus() && ctx.input(|i| i.key_pressed(Key::Enter)) {
                    attempt_unlock = true;
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if shortcut_pill(ui, palette, "ESC")
                        .interact(Sense::click())
                        .clicked()
                    {
                        state.quick_launcher_open = false;
                    }
                    if primary_button(ui, palette, "解锁 Enter", None).clicked() {
                        attempt_unlock = true;
                    }
                    let eye = if state.lock_show_password {
                        IconKind::EyeOff
                    } else {
                        IconKind::Eye
                    };
                    if icon_button_sized(ui, palette, eye, 28.0, 14.0, "显示/隐藏密码").clicked() {
                        state.lock_show_password = !state.lock_show_password;
                    }
                });
            });
        });

    if let Some(err) = state.lock_error.clone() {
        divider(ui, palette);
        Frame::new()
            .fill(palette.sidebar)
            .inner_margin(Margin::symmetric(16, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(typography::caption(err).color(palette.danger));
            });
    }

    if attempt_unlock {
        // On success `state.locked` flips to false and switches in-place to search!
        let _ = state.try_unlock();
    }
}

/// Unlocked Quick Launcher (D2): 52px header + top 6 results + 34px footer.
fn show_unlocked_launcher(
    ctx: &egui::Context,
    ui: &mut Ui,
    state: &mut AppState,
    palette: &ThemePalette,
) {
    let results: Vec<VaultRecord> = state
        .vault
        .search(&VaultFilter::All, &state.quick_launcher_query)
        .into_iter()
        .take(6)
        .cloned()
        .collect();

    if results.is_empty() {
        state.quick_launcher_selected = 0;
    } else if state.quick_launcher_selected >= results.len() {
        state.quick_launcher_selected = results.len() - 1;
    }

    // Keyboard navigation & instant actions
    let (key_down, key_up, key_enter, key_ctrl_u, key_ctrl_c) = ctx.input_mut(|i| {
        let down = i.consume_key(Modifiers::NONE, Key::ArrowDown);
        let up = i.consume_key(Modifiers::NONE, Key::ArrowUp);
        let enter = i.consume_key(Modifiers::NONE, Key::Enter);
        let ctrl_u = i.consume_key(Modifiers::COMMAND, Key::U);
        let ctrl_c = if !results.is_empty() {
            i.consume_key(Modifiers::COMMAND, Key::C)
        } else {
            false
        };
        (down, up, enter, ctrl_u, ctrl_c)
    });

    if !results.is_empty() {
        if key_down {
            state.quick_launcher_selected = (state.quick_launcher_selected + 1) % results.len();
        }
        if key_up {
            state.quick_launcher_selected =
                (state.quick_launcher_selected + results.len() - 1) % results.len();
        }
        let active_rec = &results[state.quick_launcher_selected];
        if key_enter {
            trigger_open_record(state, active_rec);
            return;
        }
        if key_ctrl_u {
            trigger_copy_username(state, active_rec);
            return;
        }
        if key_ctrl_c {
            trigger_copy_password(state, active_rec);
            return;
        }
    }

    // 1. 52px Search Header
    Frame::new()
        .fill(palette.surface)
        .corner_radius(CornerRadius {
            nw: 12,
            ne: 12,
            sw: 0,
            se: 0,
        })
        .inner_margin(Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_min_height(28.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;

                let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                paint_icon(ui.painter(), icon_rect, IconKind::Search, palette.primary);

                let input_w = (ui.available_width() - 56.0).max(120.0);
                let input_resp = ui.add_sized(
                    vec2(input_w, 26.0),
                    TextEdit::singleline(&mut state.quick_launcher_query)
                        .frame(false)
                        .font(typography::font_section_title())
                        .text_color(palette.text_primary)
                        .hint_text(
                            RichText::new("输入名称、域名、账号或标签...")
                                .font(typography::font_section_title())
                                .color(palette.text_secondary),
                        ),
                );
                if input_resp.changed() {
                    state.quick_launcher_selected = 0;
                }
                // Keep search input auto-focused while launcher is open
                if !ctx.memory(|m| m.has_focus(input_resp.id)) {
                    input_resp.request_focus();
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if shortcut_pill(ui, palette, "ESC")
                        .interact(Sense::click())
                        .clicked()
                    {
                        state.quick_launcher_open = false;
                    }
                });
            });
        });

    divider(ui, palette);

    // 2. Filtered Result List (top 6 compact 56px rows)
    let mut action: Option<LauncherRowAction> = None;

    Frame::new()
        .fill(palette.surface)
        .inner_margin(Margin::symmetric(0, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = Vec2::ZERO;

            if results.is_empty() {
                Frame::new()
                    .inner_margin(Margin::symmetric(16, 28))
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(
                                typography::label("未找到匹配的凭证记录")
                                    .color(palette.text_primary),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                typography::caption("试试搜索域名、用户名或标签，或直接新建一条记录")
                                    .color(palette.text_secondary),
                            );
                        });
                    });
            } else {
                for (idx, rec) in results.iter().enumerate() {
                    let is_selected = idx == state.quick_launcher_selected;
                    if let Some(act) = show_launcher_row(ui, palette, rec, idx, is_selected) {
                        action = Some(act);
                    }
                }
            }
        });

    if let Some(act) = action {
        match act {
            LauncherRowAction::Select(idx) => {
                state.quick_launcher_selected = idx;
            }
            LauncherRowAction::Open(idx) => {
                if let Some(rec) = results.get(idx) {
                    trigger_open_record(state, rec);
                    return;
                }
            }
            LauncherRowAction::CopyUser(idx) => {
                if let Some(rec) = results.get(idx) {
                    trigger_copy_username(state, rec);
                    return;
                }
            }
            LauncherRowAction::CopyPass(idx) => {
                if let Some(rec) = results.get(idx) {
                    trigger_copy_password(state, rec);
                    return;
                }
            }
        }
    }

    divider(ui, palette);

    // 3. 34px Footer Bar (palette.sidebar, top 1px border)
    Frame::new()
        .fill(palette.sidebar)
        .corner_radius(CornerRadius {
            nw: 0,
            ne: 0,
            sw: 12,
            se: 12,
        })
        .inner_margin(Margin::symmetric(16, 7))
        .show(ui, |ui| {
            ui.set_min_height(20.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::Label::new(
                        typography::mono_sm(
                            "↑↓ 选择 · ↵ 打开链接 · Ctrl+U 复制账号 · Ctrl+C 复制密码",
                        )
                        .color(palette.text_secondary),
                    )
                    .truncate(),
                );

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;

                    let open_main_resp = ui.add(
                        egui::Label::new(
                            typography::label_sm("打开主窗口").color(palette.text_secondary),
                        )
                        .sense(Sense::click()),
                    );
                    if open_main_resp.clicked() {
                        state.active_tab = NavTab::Vault;
                        state.quick_launcher_open = false;
                    }

                    ui.label(typography::label_sm("|").color(palette.border_strong));

                    let new_rec_color = if palette.is_dark {
                        palette.primary
                    } else {
                        palette.text_primary
                    };
                    let new_rec_resp = ui.add(
                        egui::Label::new(typography::label_sm("+ 新建记录").color(new_rec_color))
                            .sense(Sense::click()),
                    );
                    if new_rec_resp.clicked() {
                        state.active_tab = NavTab::Vault;
                        state.editing_record = Some(new_blank_record());
                        state.creating_new_record = true;
                        state.quick_launcher_open = false;
                    }
                });
            });
        });
}

enum LauncherRowAction {
    Select(usize),
    Open(usize),
    CopyUser(usize),
    CopyPass(usize),
}

fn show_launcher_row(
    ui: &mut Ui,
    palette: &ThemePalette,
    rec: &VaultRecord,
    idx: usize,
    is_selected: bool,
) -> Option<LauncherRowAction> {
    let mut action: Option<LauncherRowAction> = None;

    let row_w = ui.available_width();
    let row_h = 56.0;
    let hover_id = ui.make_persistent_id(("launcher_row_hover", idx));
    let was_hovered = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(hover_id).unwrap_or(false));

    let bg = if is_selected {
        palette.surface_active
    } else if was_hovered {
        palette.surface_hover
    } else {
        palette.surface
    };

    let inner = Frame::new()
        .fill(bg)
        .stroke(Stroke::NONE)
        .inner_margin(Margin::symmetric(16, 8))
        .show(ui, |ui| {
            ui.set_min_size(vec2((row_w - 32.0).max(200.0), row_h - 16.0));
            ui.set_max_size(vec2((row_w - 32.0).max(200.0), row_h - 16.0));

            let actions_w = if is_selected { 268.0 } else { 0.0 };
            let left_w = ((row_w - 32.0) - actions_w - if is_selected { 8.0 } else { 0.0 }).max(140.0);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;

                // Left: 32px badge + title + monospace url · user
                let left_resp = ui
                    .allocate_ui_with_layout(
                        vec2(left_w, 40.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.spacing_mut().item_spacing.x = 12.0;
                            let avatar_bg =
                                palette.avatar_color(badge_tone_to_avatar_tone(rec.badge_tone));
                            initial_avatar(
                                ui,
                                palette,
                                record_badge_char(rec),
                                avatar_bg,
                                32.0,
                                false,
                                None,
                            );

                            let text_w = (ui.available_width() - 4.0).max(80.0);
                            ui.allocate_ui_with_layout(
                                vec2(text_w, 40.0),
                                Layout::top_down(Align::LEFT),
                                |ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.add(
                                        egui::Label::new(
                                            typography::label(&rec.title)
                                                .color(palette.text_primary),
                                        )
                                        .truncate(),
                                    );
                                    let sub = format!("{} · {}", rec.url_summary(), rec.username);
                                    ui.add(
                                        egui::Label::new(
                                            typography::mono_sm(sub)
                                                .color(palette.text_secondary),
                                        )
                                        .truncate(),
                                    );
                                },
                            );
                        },
                    )
                    .response;

                let click_resp = left_resp.interact(Sense::click());
                if click_resp.double_clicked() {
                    action = Some(LauncherRowAction::Open(idx));
                } else if click_resp.clicked() {
                    action = Some(LauncherRowAction::Select(idx));
                }

                // Right: Inline action buttons on active selected row
                if is_selected {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        if launcher_inline_action(ui, palette, "密码 Ctrl+C", false).clicked() {
                            action = Some(LauncherRowAction::CopyPass(idx));
                        }
                        if launcher_inline_action(ui, palette, "账号 Ctrl+U", false).clicked() {
                            action = Some(LauncherRowAction::CopyUser(idx));
                        }
                        if launcher_inline_action(ui, palette, "打开 Enter", true).clicked() {
                            action = Some(LauncherRowAction::Open(idx));
                        }
                    });
                }
            });
        });

    let rect = inner.response.rect;
    let hovered_now = ui.rect_contains_pointer(rect);
    ui.ctx().data_mut(|d| d.insert_temp(hover_id, hovered_now));

    // 2px blue left accent bar on active row
    if is_selected && ui.is_rect_visible(rect) {
        let bar = Rect::from_min_max(rect.min, pos2(rect.left() + 2.0, rect.bottom()));
        ui.painter()
            .rect_filled(bar, CornerRadius::ZERO, palette.primary);
    }

    if action.is_none() {
        let row_click = inner.response.interact(Sense::click());
        if row_click.double_clicked() {
            action = Some(LauncherRowAction::Open(idx));
        } else if row_click.clicked() {
            action = Some(LauncherRowAction::Select(idx));
        }
    }

    action
}

fn launcher_inline_action(
    ui: &mut Ui,
    palette: &ThemePalette,
    label: &str,
    primary: bool,
) -> egui::Response {
    let font = if primary {
        typography::font_label_sm()
    } else {
        typography::font_mono_sm()
    };
    let fg = if primary {
        palette.on_accent
    } else {
        palette.text_primary
    };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, fg);
    let pad_x = if primary { 10.0 } else { 8.0 };
    let desired = vec2(galley.size().x + pad_x * 2.0, 25.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

    if ui.is_rect_visible(rect) {
        let (bg, border) = if primary {
            let bg = if response.hovered() || response.is_pointer_button_down_on() {
                palette.primary_hover
            } else {
                palette.primary
            };
            (bg, Stroke::NONE)
        } else {
            let bg = if response.hovered() || response.is_pointer_button_down_on() {
                palette.surface_hover
            } else {
                palette.surface
            };
            (bg, palette.stroke_strong())
        };
        let painter = ui.painter();
        painter.rect(rect, radius::xs(), bg, border, StrokeKind::Inside);
        painter.galley(
            pos2(
                rect.center().x - galley.size().x * 0.5,
                rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            fg,
        );
    }
    response
}

fn trigger_open_record(state: &mut AppState, rec: &VaultRecord) {
    state.vault.mark_opened(&rec.id);
    state.selected_record_id = Some(rec.id.clone());
    state.open_url(&rec.url);
    state.quick_launcher_open = false;
}

fn trigger_copy_username(state: &mut AppState, rec: &VaultRecord) {
    state.selected_record_id = Some(rec.id.clone());
    state.copy_plain(&rec.username, "账号");
    state.quick_launcher_open = false;
}

fn trigger_copy_password(state: &mut AppState, rec: &VaultRecord) {
    state.selected_record_id = Some(rec.id.clone());
    state.copy_secret_with_autoclear(&rec.password, "已复制密码");
    state.quick_launcher_open = false;
}
