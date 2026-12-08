//! System screens: Master Password Lock (D6a), Settings & Design System Showcase (D6b),
//! and Tray Standby / Floating Overlay Preview (`_1` & `_2`).
//!
//! Strictly follows Stitch Dark/Light tokens, 1px hairline borders, tonal surface steps,
//! and zero blur or drop shadows.

use egui::{
    Align, Align2, Color32, ComboBox, CornerRadius, Frame, Id, Key, Layout, Margin, Rect,
    Response, RichText, Sense, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, Vec2, Window, pos2,
    vec2,
};
use keymesh_core::{QrMatrix, VaultStore};
use keymesh_net::OnlineStatus;

use crate::icons::{IconKind, paint_icon};
use crate::state::{
    AppState, LayoutViewportMode, NavTab, SettingsSection, TrayPreviewVariant,
};
use crate::theme::{ThemeMode, ThemePalette, radius, spacing, typography};
use crate::widgets::{
    divider, initial_avatar, numeric_badge, paint_qr_matrix, primary_button,
    render_design_system_showcase, secondary_button, segmented_control, shortcut_pill,
    toggle_switch,
};

// =============================================================================
// 1. D6a — Master Password Lock & First-Run Onboarding Screen
// =============================================================================

/// Master password lock & first-run onboarding screen (D6a: `d6a` / `light_3`).
pub fn show_lock_screen(ui: &mut egui::Ui, state: &mut AppState, palette: &ThemePalette) {
    let full_rect = ui.max_rect();
    let inset_bg = if palette.is_dark {
        palette.input
    } else {
        palette.canvas
    };

    // Centered 380px lock card
    let card_w = 380.0_f32.min((full_rect.width() - 32.0).max(280.0));
    let approx_h = if state.first_run_onboarding { 460.0 } else { 415.0 };
    let top_margin = ((full_rect.height() - approx_h) * 0.45).max(24.0);
    let left_margin = ((full_rect.width() - card_w) * 0.5).max(16.0);

    let card_area = Rect::from_min_size(
        pos2(full_rect.left() + left_margin, full_rect.top() + top_margin),
        vec2(card_w, full_rect.height() - top_margin - 56.0),
    );

    ui.scope_builder(UiBuilder::new().max_rect(card_area), |ui| {
        Frame::new()
            .fill(palette.surface)
            .stroke(palette.stroke_subtle())
            .corner_radius(radius::lg())
            .inner_margin(Margin::same(spacing::MODAL_PADDING as i8))
            .show(ui, |ui| {
                ui.set_width((card_w - spacing::MODAL_PADDING * 2.0).max(220.0));

                // Top Logo + Title + Badge
                ui.vertical_centered(|ui| {
                    let (badge_rect, _) = ui.allocate_exact_size(Vec2::splat(48.0), Sense::hover());
                    if ui.is_rect_visible(badge_rect) {
                        ui.painter().rect(
                            badge_rect,
                            radius::md(),
                            inset_bg,
                            palette.stroke_strong(),
                            StrokeKind::Inside,
                        );
                        paint_icon(
                            ui.painter(),
                            Rect::from_center_size(badge_rect.center(), Vec2::splat(24.0)),
                            IconKind::ShieldCheck,
                            palette.primary,
                        );
                    }

                    ui.add_space(10.0);
                    ui.label(typography::page_title("KeyMesh").color(palette.text_primary));
                    ui.add_space(6.0);

                    Frame::new()
                        .fill(inset_bg)
                        .stroke(palette.stroke_subtle())
                        .corner_radius(radius::pill())
                        .inner_margin(Margin::symmetric(10, 4))
                        .show(ui, |ui| {
                            ui.label(
                                typography::caption("本地 AES-256-GCM 加密 · 无服务器")
                                    .color(palette.text_secondary),
                            );
                        });
                });

                ui.add_space(22.0);

                // Master Password Form
                if state.first_run_onboarding {
                    render_onboarding_form(ui, state, palette);
                } else {
                    render_unlock_form(ui, state, palette);
                }

                ui.add_space(16.0);
                divider(ui, palette);
                ui.add_space(12.0);

                // Footer links: 切换数据文件 | 恢复加密备份
                ui.horizontal(|ui| {
                    let avail = ui.available_width();
                    let links_est = 180.0;
                    let pad = ((avail - links_est) * 0.5).max(0.0);
                    ui.add_space(pad);

                    if subtle_link_button(ui, palette, "切换数据文件").clicked() {
                        handle_switch_vault_file(state);
                    }
                    ui.label(typography::label_sm("|").color(palette.border_strong));
                    if subtle_link_button(ui, palette, "恢复加密备份").clicked() {
                        handle_restore_backup_from_lock(state);
                    }
                });
            });
    });

    // Bottom-Left Status Pill: Tox 后台待机中（锁屏不显示消息内容）
    let pill_rect = Rect::from_min_size(
        pos2(full_rect.left() + 20.0, full_rect.bottom() - 48.0),
        vec2((full_rect.width() - 40.0).max(200.0), 32.0),
    );
    ui.scope_builder(UiBuilder::new().max_rect(pill_rect), |ui| {
        Frame::new()
            .fill(palette.surface)
            .stroke(palette.stroke_subtle())
            .corner_radius(radius::pill())
            .inner_margin(Margin::symmetric(12, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    ui.painter().circle_filled(dot_rect.center(), 4.0, palette.warning);
                    ui.label(
                        typography::caption("Tox 后台待机中（锁屏不显示消息内容）")
                            .color(palette.text_secondary),
                    );
                });
            });
    });
}

fn render_unlock_form(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    ui.label(typography::label("主密码").color(palette.text_primary));
    ui.add_space(6.0);

    let mut submit = false;
    Frame::new()
        .fill(palette.input)
        .stroke(Stroke::new(1.0, palette.primary))
        .corner_radius(radius::sm())
        .inner_margin(Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let edit_w = (ui.available_width() - 32.0).max(120.0);
                let resp = ui.add_sized(
                    vec2(edit_w, 22.0),
                    TextEdit::singleline(&mut state.lock_input)
                        .password(!state.lock_show_password)
                        .frame(false)
                        .font(typography::font_mono_code())
                        .text_color(palette.text_primary)
                        .hint_text(
                            RichText::new("输入主密码以解锁本地保险库")
                                .font(typography::font_body())
                                .color(palette.text_muted),
                        ),
                );
                if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    submit = true;
                }
                if resp.changed() {
                    state.lock_error = None;
                }

                let eye_icon = if state.lock_show_password {
                    IconKind::EyeOff
                } else {
                    IconKind::Eye
                };
                let (eye_rect, eye_resp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                if ui.is_rect_visible(eye_rect) {
                    if eye_resp.hovered() {
                        ui.painter().rect_filled(eye_rect, radius::xs(), palette.surface_hover);
                    }
                    let fg = if eye_resp.hovered() {
                        palette.text_primary
                    } else {
                        palette.text_secondary
                    };
                    paint_icon(
                        ui.painter(),
                        Rect::from_center_size(eye_rect.center(), Vec2::splat(16.0)),
                        eye_icon,
                        fg,
                    );
                }
                if eye_resp.on_hover_text("显示或隐藏主密码").clicked() {
                    state.lock_show_password = !state.lock_show_password;
                }
            });
        });

    if let Some(err) = &state.lock_error {
        ui.add_space(6.0);
        ui.label(typography::caption(err).color(palette.danger));
    }

    ui.add_space(14.0);

    // Full-width Unlock button
    if full_width_primary_button(ui, palette, "解锁保险库 (Enter)", 38.0).clicked() {
        submit = true;
    }

    if submit {
        state.try_unlock();
    }

    ui.add_space(10.0);
    ui.vertical_centered(|ui| {
        ui.label(
            typography::caption("忘记主密码无法找回 · 所有密钥仅存于本机")
                .color(palette.text_secondary),
        );
        ui.add_space(4.0);
        if subtle_link_button(ui, palette, "首次使用？创建新保险库").clicked() {
            state.first_run_onboarding = true;
            state.lock_input.clear();
            state.lock_confirm_input.clear();
            state.lock_error = None;
        }
    });
}

fn render_onboarding_form(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    ui.label(typography::label("创建新主密码").color(palette.text_primary));
    ui.add_space(6.0);

    let mut submit = false;
    Frame::new()
        .fill(palette.input)
        .stroke(Stroke::new(1.0, palette.primary))
        .corner_radius(radius::sm())
        .inner_margin(Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let edit_w = (ui.available_width() - 32.0).max(120.0);
                ui.add_sized(
                    vec2(edit_w, 22.0),
                    TextEdit::singleline(&mut state.lock_input)
                        .password(!state.lock_show_password)
                        .frame(false)
                        .font(typography::font_mono_code())
                        .text_color(palette.text_primary)
                        .hint_text(
                            RichText::new("至少 6 位字符，用于加密本地保险库")
                                .font(typography::font_body())
                                .color(palette.text_muted),
                        ),
                );
                let eye_icon = if state.lock_show_password {
                    IconKind::EyeOff
                } else {
                    IconKind::Eye
                };
                let (eye_rect, eye_resp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                if ui.is_rect_visible(eye_rect) {
                    paint_icon(
                        ui.painter(),
                        Rect::from_center_size(eye_rect.center(), Vec2::splat(16.0)),
                        eye_icon,
                        palette.text_secondary,
                    );
                }
                if eye_resp.clicked() {
                    state.lock_show_password = !state.lock_show_password;
                }
            });
        });

    ui.add_space(10.0);
    ui.label(typography::label("确认主密码").color(palette.text_primary));
    ui.add_space(6.0);

    Frame::new()
        .fill(palette.input)
        .stroke(palette.stroke_subtle())
        .corner_radius(radius::sm())
        .inner_margin(Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let resp = ui.add_sized(
                vec2(ui.available_width(), 22.0),
                TextEdit::singleline(&mut state.lock_confirm_input)
                    .password(!state.lock_show_password)
                    .frame(false)
                    .font(typography::font_mono_code())
                    .text_color(palette.text_primary)
                    .hint_text(
                        RichText::new("再次输入主密码确认")
                            .font(typography::font_body())
                            .color(palette.text_muted),
                    ),
            );
            if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                submit = true;
            }
        });

    if let Some(err) = &state.lock_error {
        ui.add_space(6.0);
        ui.label(typography::caption(err).color(palette.danger));
    }

    ui.add_space(14.0);
    if full_width_primary_button(ui, palette, "创建新保险库并解锁 (Enter)", 38.0).clicked() {
        submit = true;
    }

    if submit {
        state.try_unlock();
    }

    ui.add_space(8.0);
    ui.vertical_centered(|ui| {
        if subtle_link_button(ui, palette, "已有保险库？返回主密码解锁").clicked() {
            state.first_run_onboarding = false;
            state.lock_error = None;
        }
    });
}

fn handle_switch_vault_file(state: &mut AppState) {
    if let Some(path) = rfd::FileDialog::new()
        .set_title("选择 KeyMesh 加密保险库文件")
        .add_filter("KeyMesh 保险库", &["kmv", "kmvault", "json"])
        .pick_file()
    {
        state.settings.vault_file_path = path.clone();
        if !state.lock_input.is_empty() {
            match VaultStore::load_encrypted(&path, &state.lock_input) {
                Ok(loaded) => {
                    state.vault = loaded;
                    state.selected_record_id = state.vault.records.first().map(|r| r.id.clone());
                    state.master_password = state.lock_input.clone();
                    state.locked = false;
                    state.lock_input.clear();
                    state.lock_error = None;
                    state.show_toast("已加载并解锁新数据文件");
                }
                Err(_) => {
                    state.lock_error =
                        Some("已切换数据文件，请输入该文件对应的主密码解锁".to_owned());
                }
            }
        } else {
            state.lock_error = None;
            state.show_toast(format!(
                "已切换数据文件：{}",
                path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("vault.kmv")
            ));
        }
    }
}

fn handle_restore_backup_from_lock(state: &mut AppState) {
    if let Some(path) = rfd::FileDialog::new()
        .set_title("选择 KeyMesh 加密备份文件")
        .add_filter("KeyMesh 加密备份", &["kmvault", "kmv", "json", "bak"])
        .pick_file()
    {
        let pw = if state.lock_input.is_empty() {
            state.master_password.clone()
        } else {
            state.lock_input.clone()
        };
        match std::fs::read(&path)
            .map_err(keymesh_core::VaultError::Io)
            .and_then(|bytes| VaultStore::import_backup_bytes(&bytes, &pw))
        {
            Ok(loaded) => {
                let count = loaded.count_total();
                state.vault = loaded;
                state.selected_record_id = state.vault.records.first().map(|r| r.id.clone());
                state.master_password = pw;
                state.locked = false;
                state.lock_input.clear();
                state.lock_error = None;
                state.show_toast(format!("已从加密备份恢复 {count} 条凭证记录"));
            }
            Err(_) => {
                state.lock_error =
                    Some("解密备份失败：请先在上方输入该备份对应的主密码后再试".to_owned());
            }
        }
    }
}

fn full_width_primary_button(
    ui: &mut Ui,
    palette: &ThemePalette,
    label: &str,
    height: f32,
) -> Response {
    let w = ui.available_width().max(120.0);
    let (rect, response) = ui.allocate_exact_size(vec2(w, height), Sense::click());
    if ui.is_rect_visible(rect) {
        let bg = if response.is_pointer_button_down_on() || response.hovered() {
            palette.primary_hover
        } else {
            palette.primary
        };
        ui.painter().rect_filled(rect, radius::sm(), bg);
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            typography::font_label(),
            palette.on_accent,
        );
    }
    response
}

fn subtle_link_button(ui: &mut Ui, palette: &ThemePalette, label: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        typography::font_label_sm(),
        palette.text_secondary,
    );
    let (rect, response) =
        ui.allocate_exact_size(vec2(galley.size().x + 4.0, 20.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let fg = if response.hovered() {
            palette.text_primary
        } else {
            palette.text_secondary
        };
        ui.painter().galley(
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

// =============================================================================
// 2. D6b — Settings & Design System Showcase
// =============================================================================

fn settings_nav_label(section: SettingsSection) -> &'static str {
    match section {
        SettingsSection::Security => "安全与隐私",
        SettingsSection::Appearance => "快捷与外观",
        SettingsSection::NetworkVoice => "Tox 网络与语音",
        SettingsSection::Backup => "数据与备份",
        SettingsSection::AboutDesignSystem => "关于与开源协议",
    }
}

/// Settings screen (D6b: `d6b` / `light_2`), including responsive mobile tabs and the Design System Showcase.
pub fn show_settings(ui: &mut egui::Ui, state: &mut AppState, palette: &ThemePalette) {
    let avail = ui.available_size();
    let is_wide = avail.x > 720.0;

    if is_wide {
        let nav_w = 200.0;
        let content_w = (avail.x - nav_w).max(320.0);

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;

            // Left 200px Settings Sub-Navigation Sidebar
            ui.allocate_ui_with_layout(
                vec2(nav_w, avail.y),
                Layout::top_down(Align::LEFT),
                |ui| {
                    let side_rect = ui.max_rect();
                    ui.painter().rect_filled(side_rect, CornerRadius::ZERO, palette.sidebar);
                    ui.painter().line_segment(
                        [
                            pos2(side_rect.right() - 0.5, side_rect.top()),
                            pos2(side_rect.right() - 0.5, side_rect.bottom()),
                        ],
                        palette.stroke_subtle(),
                    );

                    Frame::new()
                        .inner_margin(Margin::same(spacing::CARD_PADDING as i8))
                        .show(ui, |ui| {
                            ui.set_width(nav_w - spacing::CARD_PADDING * 2.0);
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.add_space(8.0);
                                ui.label(
                                    typography::page_title("系统设置").color(palette.text_primary),
                                );
                            });
                            ui.add_space(12.0);

                            for section in SettingsSection::ALL {
                                let active = state.settings_section == section;
                                if settings_sidebar_item(
                                    ui,
                                    palette,
                                    settings_nav_label(section),
                                    active,
                                )
                                .clicked()
                                {
                                    state.settings_section = section;
                                }
                                ui.add_space(4.0);
                            }
                        });
                },
            );

            // Right Settings Content Area
            ui.allocate_ui_with_layout(
                vec2(content_w, avail.y),
                Layout::top_down(Align::LEFT),
                |ui| {
                    ui.set_min_size(vec2(content_w, avail.y));
                    ui.set_max_size(vec2(content_w, avail.y));
                    render_settings_body(ui, state, palette, true);
                },
            );
        });
    } else {
        // Mobile / narrow layout: horizontal scrollable sub-nav tabs at top
        Frame::new()
            .fill(palette.sidebar)
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(typography::page_title("系统设置").color(palette.text_primary));
                ui.add_space(8.0);
                egui::ScrollArea::horizontal()
                    .id_salt("settings_mobile_tabs")
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            for section in SettingsSection::ALL {
                                let active = state.settings_section == section;
                                if settings_mobile_tab(
                                    ui,
                                    palette,
                                    settings_nav_label(section),
                                    active,
                                )
                                .clicked()
                                {
                                    state.settings_section = section;
                                }
                            }
                        });
                    });
            });
        divider(ui, palette);
        render_settings_body(ui, state, palette, false);
    }

    // Settings modals
    render_change_master_pw_modal(ui.ctx(), state, palette);
    render_tox_qr_modal(ui.ctx(), state, palette);
}

fn settings_sidebar_item(
    ui: &mut Ui,
    palette: &ThemePalette,
    label: &str,
    active: bool,
) -> Response {
    let w = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(w, 36.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if active {
            let bg = if palette.is_dark {
                palette.surface_active
            } else {
                palette.surface
            };
            let stroke = if palette.is_dark {
                Stroke::NONE
            } else {
                palette.stroke_subtle()
            };
            painter.rect(rect, radius::sm(), bg, stroke, StrokeKind::Inside);
            let bar = Rect::from_min_max(
                pos2(rect.left() + 1.0, rect.top() + 4.0),
                pos2(rect.left() + 3.0, rect.bottom() - 4.0),
            );
            painter.rect_filled(bar, CornerRadius::same(1), palette.primary);
        } else if response.hovered() {
            painter.rect_filled(rect, radius::sm(), palette.surface_hover);
        }

        let fg = if active || response.hovered() {
            palette.text_primary
        } else {
            palette.text_secondary
        };
        painter.text(
            pos2(rect.left() + 12.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            typography::font_label(),
            fg,
        );
    }
    response
}

fn settings_mobile_tab(
    ui: &mut Ui,
    palette: &ThemePalette,
    label: &str,
    active: bool,
) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), typography::font_label_sm(), palette.text_primary);
    let desired = vec2(galley.size().x + 20.0, 28.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
    if ui.is_rect_visible(rect) {
        let (bg, border, fg) = if active {
            (palette.primary, Stroke::NONE, palette.on_accent)
        } else if response.hovered() {
            (palette.surface_hover, palette.stroke_subtle(), palette.text_primary)
        } else {
            (palette.surface, palette.stroke_subtle(), palette.text_secondary)
        };
        ui.painter()
            .rect(rect, radius::pill(), bg, border, StrokeKind::Inside);
        ui.painter().galley(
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

fn render_settings_body(
    ui: &mut Ui,
    state: &mut AppState,
    palette: &ThemePalette,
    wide: bool,
) {
    if state.settings_section == SettingsSection::AboutDesignSystem {
        let pad = if wide { 20.0 } else { 12.0 };
        Frame::new()
            .inner_margin(Margin::symmetric(pad as i8, 14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                render_about_summary_card(ui, palette);
                ui.add_space(12.0);
                // `render_design_system_showcase` manages its own ScrollArea smoothly
                render_design_system_showcase(ui, palette);
            });
        return;
    }

    egui::ScrollArea::vertical()
        .id_salt(("settings_body_scroll", state.settings_section))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let pad = if wide { spacing::SECTION_GAP } else { 12.0 };
            let avail = (ui.available_width() - pad * 2.0).max(260.0);
            let content_w = avail.min(680.0);
            let side_pad = ((ui.available_width() - content_w) * 0.5).max(pad);

            Frame::new()
                .inner_margin(Margin {
                    left: side_pad as i8,
                    right: side_pad as i8,
                    top: (if wide { 20 } else { 12 }),
                    bottom: 24,
                })
                .show(ui, |ui| {
                    ui.set_width(content_w);

                    match state.settings_section {
                        SettingsSection::Security => {
                            render_security_policy_card(ui, state, palette);
                            ui.add_space(18.0);
                            render_shortcuts_and_system_card(ui, state, palette);
                            ui.add_space(18.0);
                            render_tox_network_summary_card(ui, state, palette);
                        }
                        SettingsSection::Appearance => {
                            render_shortcuts_and_system_card(ui, state, palette);
                            ui.add_space(18.0);
                            render_security_policy_card(ui, state, palette);
                            ui.add_space(18.0);
                            render_tox_network_summary_card(ui, state, palette);
                        }
                        SettingsSection::NetworkVoice => {
                            render_network_voice_detail_section(ui, state, palette);
                        }
                        SettingsSection::Backup => {
                            render_backup_section(ui, state, palette);
                        }
                        SettingsSection::AboutDesignSystem => {}
                    }
                });
        });
}

/// Grouped settings card container matching Stitch D6b (`surface`, 1px `border_subtle`, 8px radius).
fn settings_card(
    ui: &mut Ui,
    palette: &ThemePalette,
    title: &str,
    add_rows: impl FnOnce(&mut Ui),
) {
    Frame::new()
        .fill(palette.surface)
        .stroke(palette.stroke_subtle())
        .corner_radius(radius::md())
        .inner_margin(Margin::ZERO)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            Frame::new()
                .inner_margin(Margin::symmetric(16, 11))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(typography::section_title(title).color(palette.text_primary));
                });
            divider(ui, palette);
            add_rows(ui);
        });
}

/// Single settings row inside a grouped card (`16px` horizontal, `10px` vertical padding).
fn settings_row(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    Frame::new()
        .inner_margin(Margin::symmetric(16, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
}

fn render_security_policy_card(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    settings_card(ui, palette, "安全策略", |ui| {
        // Row 1: 修改主密码
        settings_row(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(typography::label("修改主密码").color(palette.text_primary));
                    ui.label(
                        typography::caption("重新加密本地 AES-256-GCM 保险库密钥")
                            .color(palette.text_secondary),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary_button(ui, palette, "修改", None).clicked() {
                        state.change_pw_modal_open = true;
                    }
                });
            });
        });
        divider(ui, palette);

        // Row 2: 自动锁定超时
        settings_row(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(typography::label("自动锁定超时").color(palette.text_primary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let current_text = auto_lock_label(state.settings.auto_lock_minutes);
                    ComboBox::from_id_salt("keymesh_auto_lock_combo")
                        .width(148.0)
                        .selected_text(current_text)
                        .show_ui(ui, |ui| {
                            for mins in [5u32, 15, 30, 0] {
                                ui.selectable_value(
                                    &mut state.settings.auto_lock_minutes,
                                    mins,
                                    auto_lock_label(mins),
                                );
                            }
                        });
                });
            });
        });
        divider(ui, palette);

        // Row 3: 系统锁屏时立即锁定
        settings_row(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(typography::label("系统锁屏时立即锁定").color(palette.text_primary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    toggle_switch(ui, palette, &mut state.settings.lock_on_os_lock);
                });
            });
        });
        divider(ui, palette);

        // Row 4: 剪贴板密码自动清空
        settings_row(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(typography::label("剪贴板密码自动清空").color(palette.text_primary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let prev = state.settings.clipboard_clear_secs;
                    let current_text = clipboard_clear_label(prev);
                    ComboBox::from_id_salt("keymesh_clipboard_clear_combo")
                        .width(148.0)
                        .selected_text(current_text)
                        .show_ui(ui, |ui| {
                            for secs in [10u32, 20, 60, 0] {
                                ui.selectable_value(
                                    &mut state.settings.clipboard_clear_secs,
                                    secs,
                                    clipboard_clear_label(secs),
                                );
                            }
                        });
                    if state.settings.clipboard_clear_secs != prev {
                        state.clipboard.total_secs = state.settings.clipboard_clear_secs.max(1);
                    }
                });
            });
        });
    });
}

fn auto_lock_label(mins: u32) -> &'static str {
    match mins {
        5 => "5 分钟无操作",
        15 => "15 分钟无操作",
        30 => "30 分钟无操作",
        0 => "从不",
        _ => "15 分钟无操作",
    }
}

fn clipboard_clear_label(secs: u32) -> &'static str {
    match secs {
        10 => "10 秒后清空",
        20 => "20 秒后清空",
        60 => "60 秒后清空",
        0 => "关闭",
        _ => "20 秒后清空",
    }
}

fn render_shortcuts_and_system_card(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    settings_card(ui, palette, "快捷与系统", |ui| {
        // Row 1: 全局快启呼出快捷键
        settings_row(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(typography::label("全局快启呼出快捷键").color(palette.text_primary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    shortcut_pill(ui, palette, &state.settings.global_hotkey);
                });
            });
        });
        divider(ui, palette);

        // Row 2: 外观主题
        settings_row(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(typography::label("外观主题").color(palette.text_primary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let mut idx = state.settings.theme_mode.to_index();
                    ui.allocate_ui_with_layout(
                        vec2(216.0, 32.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            if segmented_control(ui, palette, &["深色", "浅色", "跟随系统"], &mut idx)
                                .changed()
                            {
                                state.settings.theme_mode = ThemeMode::from_index(idx);
                            }
                        },
                    );
                });
            });
        });
        divider(ui, palette);

        // Row 3: 视图预览模式
        settings_row(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(typography::label("视图预览模式").color(palette.text_primary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let mut mode_idx = match state.settings.layout_mode {
                        LayoutViewportMode::Desktop => 0,
                        LayoutViewportMode::MobilePreview => 1,
                        LayoutViewportMode::TrayStandbyPreview => 2,
                    };
                    ui.allocate_ui_with_layout(
                        vec2(270.0, 32.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            if segmented_control(
                                ui,
                                palette,
                                &["桌面工作台", "手机 390×844", "托盘悬浮窗"],
                                &mut mode_idx,
                            )
                            .changed()
                            {
                                state.settings.layout_mode = match mode_idx {
                                    1 => LayoutViewportMode::MobilePreview,
                                    2 => LayoutViewportMode::TrayStandbyPreview,
                                    _ => LayoutViewportMode::Desktop,
                                };
                            }
                        },
                    );
                });
            });
        });
        divider(ui, palette);

        // Row 4: 关闭窗口时最小化到托盘
        settings_row(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    typography::label("关闭窗口时最小化到托盘 (释放界面内存)")
                        .color(palette.text_primary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    toggle_switch(ui, palette, &mut state.settings.minimize_to_tray);
                });
            });
        });
        divider(ui, palette);

        // Row 5: 开机自启动
        settings_row(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(typography::label("开机自启动").color(palette.text_primary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    toggle_switch(ui, palette, &mut state.settings.auto_start);
                });
            });
        });
    });
}

fn render_tox_network_summary_card(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    let inset_bg = if palette.is_dark {
        palette.input
    } else {
        palette.canvas
    };

    settings_card(ui, palette, "Tox 与 WebRTC 网络摘要", |ui| {
        // Row 1: 我的 Tox ID
        settings_row(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(typography::label("我的 Tox ID").color(palette.text_primary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary_button(ui, palette, "显示二维码", None).clicked() {
                        state.tox_qr_modal_open = true;
                    }
                    if secondary_button(ui, palette, "复制", None).clicked() {
                        let id = state.identity.tox_id();
                        state.copy_plain(&id, "Tox ID");
                    }
                    Frame::new()
                        .fill(inset_bg)
                        .stroke(palette.stroke_subtle())
                        .corner_radius(radius::sm())
                        .inner_margin(Margin::symmetric(10, 5))
                        .show(ui, |ui| {
                            ui.label(
                                typography::mono_sm(state.identity.short_display())
                                    .color(palette.text_secondary),
                            );
                        });
                });
            });
        });
        divider(ui, palette);

        // Row 2: 启用 Tox P2P 网络
        settings_row(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(typography::label("启用 Tox P2P 网络").color(palette.text_primary));
                    ui.label(
                        typography::caption("关闭后进入纯本地零外联离线模式")
                            .color(palette.text_secondary),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if toggle_switch(ui, palette, &mut state.identity.p2p_enabled).changed() {
                        if state.identity.p2p_enabled {
                            state.show_toast("已重新连接 Tox P2P 去中心化网络");
                        } else {
                            state.show_toast("已进入纯本地零外联离线模式");
                        }
                    }
                });
            });
        });
        divider(ui, palette);

        // Row 3: 语音输入/输出设备 + collapsible 高级 STUN / TURN 设置
        settings_row(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(typography::label("语音输入/输出设备").color(palette.text_primary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let chevron = if state.show_stun_turn_advanced {
                        IconKind::ChevronDown
                    } else {
                        IconKind::ChevronRight
                    };
                    if inline_chevron_button(ui, palette, "高级 STUN / TURN 设置", chevron)
                        .clicked()
                    {
                        state.show_stun_turn_advanced = !state.show_stun_turn_advanced;
                    }
                });
            });

            ui.add_space(8.0);
            render_audio_device_selectors(ui, state, palette, "summary");

            if state.show_stun_turn_advanced {
                ui.add_space(10.0);
                render_stun_turn_editor(ui, state, palette, inset_bg);
            }
        });
    });
}

fn render_audio_device_selectors(
    ui: &mut Ui,
    state: &mut AppState,
    palette: &ThemePalette,
    salt: &str,
) {
    let wide = ui.available_width() > 440.0;
    let mics = state.voice.audio_devices.microphones.clone();
    let speakers = state.voice.audio_devices.speakers.clone();
    let cur_mic = mics
        .get(state.voice.audio_devices.selected_mic)
        .cloned()
        .unwrap_or_default();
    let cur_spk = speakers
        .get(state.voice.audio_devices.selected_speaker)
        .cloned()
        .unwrap_or_default();

    if wide {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let col_w = ((ui.available_width() - 12.0) * 0.5).max(160.0);
            ui.vertical(|ui| {
                ui.set_width(col_w);
                ui.label(typography::caption("输入麦克风").color(palette.text_secondary));
                ui.add_space(3.0);
                ComboBox::from_id_salt(("mic_combo", salt))
                    .width(col_w)
                    .selected_text(&cur_mic)
                    .show_ui(ui, |ui| {
                        for (idx, name) in mics.iter().enumerate() {
                            if ui
                                .selectable_label(state.voice.audio_devices.selected_mic == idx, name)
                                .clicked()
                            {
                                let _ = state.voice.select_microphone(idx);
                            }
                        }
                    });
            });

            ui.vertical(|ui| {
                ui.set_width(col_w);
                ui.label(typography::caption("输出扬声器").color(palette.text_secondary));
                ui.add_space(3.0);
                ComboBox::from_id_salt(("spk_combo", salt))
                    .width(col_w)
                    .selected_text(&cur_spk)
                    .show_ui(ui, |ui| {
                        for (idx, name) in speakers.iter().enumerate() {
                            if ui
                                .selectable_label(
                                    state.voice.audio_devices.selected_speaker == idx,
                                    name,
                                )
                                .clicked()
                            {
                                let _ = state.voice.select_speaker(idx);
                            }
                        }
                    });
            });
        });
    } else {
        let w = ui.available_width();
        ui.label(typography::caption("输入麦克风").color(palette.text_secondary));
        ComboBox::from_id_salt(("mic_combo_m", salt))
            .width(w)
            .selected_text(&cur_mic)
            .show_ui(ui, |ui| {
                for (idx, name) in mics.iter().enumerate() {
                    if ui
                        .selectable_label(state.voice.audio_devices.selected_mic == idx, name)
                        .clicked()
                    {
                        let _ = state.voice.select_microphone(idx);
                    }
                }
            });
        ui.add_space(6.0);
        ui.label(typography::caption("输出扬声器").color(palette.text_secondary));
        ComboBox::from_id_salt(("spk_combo_m", salt))
            .width(w)
            .selected_text(&cur_spk)
            .show_ui(ui, |ui| {
                for (idx, name) in speakers.iter().enumerate() {
                    if ui
                        .selectable_label(state.voice.audio_devices.selected_speaker == idx, name)
                        .clicked()
                    {
                        let _ = state.voice.select_speaker(idx);
                    }
                }
            });
    }
}

fn inline_chevron_button(
    ui: &mut Ui,
    palette: &ThemePalette,
    label: &str,
    icon: IconKind,
) -> Response {
    let fg_idle = if palette.is_dark {
        palette.primary
    } else {
        palette.text_primary
    };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), typography::font_label_sm(), fg_idle);
    let desired = vec2(galley.size().x + 34.0, 26.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if !palette.is_dark || response.hovered() {
            let bg = if response.hovered() {
                palette.surface_active
            } else {
                palette.surface_hover
            };
            painter.rect(rect, radius::sm(), bg, palette.stroke_strong(), StrokeKind::Inside);
        }
        let fg = if response.hovered() {
            palette.text_primary
        } else {
            fg_idle
        };
        let text_x = rect.left() + 8.0;
        let cy = rect.center().y;
        painter.galley(pos2(text_x, cy - galley.size().y * 0.5), galley, fg);
        paint_icon(
            painter,
            Rect::from_center_size(pos2(rect.right() - 12.0, cy), Vec2::splat(13.0)),
            icon,
            fg,
        );
    }
    response
}

fn render_network_voice_detail_section(
    ui: &mut Ui,
    state: &mut AppState,
    palette: &ThemePalette,
) {
    let inset_bg = if palette.is_dark {
        palette.input
    } else {
        palette.canvas
    };

    settings_card(ui, palette, "Tox 身份资料与二维码", |ui| {
        settings_row(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                let qr = QrMatrix::encode_payload(&state.identity.qr_uri());
                Frame::new()
                    .fill(Color32::WHITE)
                    .stroke(palette.stroke_strong())
                    .corner_radius(radius::md())
                    .inner_margin(Margin::same(8))
                    .show(ui, |ui| {
                        paint_qr_matrix(ui, 132.0, qr.size, |x, y| qr.get(x, y));
                    });

                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    ui.label(typography::caption("本机昵称").color(palette.text_secondary));
                    ui.add_sized(
                        vec2(ui.available_width().min(320.0), 28.0),
                        TextEdit::singleline(&mut state.identity.nickname)
                            .font(typography::font_body())
                            .text_color(palette.text_primary),
                    );

                    ui.label(typography::caption("个性签名 / 状态消息").color(palette.text_secondary));
                    ui.add_sized(
                        vec2(ui.available_width().min(320.0), 28.0),
                        TextEdit::singleline(&mut state.identity.status_message)
                            .font(typography::font_body())
                            .text_color(palette.text_primary),
                    );

                    let mut status_idx = match state.identity.online_status {
                        OnlineStatus::Online => 0,
                        OnlineStatus::Away => 1,
                        OnlineStatus::Busy => 2,
                        OnlineStatus::Offline => 3,
                    };
                    ui.allocate_ui(vec2(ui.available_width().min(280.0), 32.0), |ui| {
                        if segmented_control(
                            ui,
                            palette,
                            &["在线", "离开", "忙碌", "离线"],
                            &mut status_idx,
                        )
                        .changed()
                        {
                            state.identity.set_status(match status_idx {
                                1 => OnlineStatus::Away,
                                2 => OnlineStatus::Busy,
                                3 => OnlineStatus::Offline,
                                _ => OnlineStatus::Online,
                            });
                        }
                    });
                });
            });
        });
        divider(ui, palette);

        settings_row(ui, |ui| {
            ui.label(
                typography::label("完整 76 位 Tox ID（X25519 公钥 + Nospam + 校验和）")
                    .color(palette.text_primary),
            );
            ui.add_space(6.0);
            let full_id = state.identity.tox_id();
            Frame::new()
                .fill(inset_bg)
                .stroke(palette.stroke_subtle())
                .corner_radius(radius::sm())
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(
                        egui::Label::new(
                            typography::mono_code(&full_id).color(palette.text_primary),
                        )
                        .wrap(),
                    );
                });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if primary_button(ui, palette, "复制完整 Tox ID", Some(IconKind::Copy)).clicked() {
                    state.copy_plain(&full_id, "完整 Tox ID");
                }
                if secondary_button(ui, palette, "重置 Nospam 防骚扰码", Some(IconKind::RefreshCw))
                    .clicked()
                {
                    state.identity.regenerate_nospam();
                    state.show_toast("已重新生成 Nospam，Tox ID 已更新（原好友不受影响）");
                }
            });
        });
    });

    ui.add_space(18.0);

    settings_card(ui, palette, "P2P 网络与 WebRTC 语音", |ui| {
        settings_row(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(typography::label("启用 Tox P2P 网络").color(palette.text_primary));
                    ui.label(
                        typography::caption("关闭后进入纯本地零外联离线模式，仅使用密码保险库")
                            .color(palette.text_secondary),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    toggle_switch(ui, palette, &mut state.identity.p2p_enabled);
                });
            });
        });
        divider(ui, palette);

        settings_row(ui, |ui| {
            render_audio_device_selectors(ui, state, palette, "detail");
        });
        divider(ui, palette);

        settings_row(ui, |ui| {
            ui.label(typography::label("STUN / TURN 中继服务器").color(palette.text_primary));
            ui.add_space(6.0);
            render_stun_turn_editor(ui, state, palette, inset_bg);
        });
    });
}

fn render_stun_turn_editor(
    ui: &mut Ui,
    state: &mut AppState,
    palette: &ThemePalette,
    inset_bg: Color32,
) {
    let count = state.identity.stun_turn_list().len();
    Frame::new()
        .fill(inset_bg)
        .stroke(palette.stroke_subtle())
        .corner_radius(radius::sm())
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    typography::caption(format!(
                        "每行一个免鉴权 STUN 节点（已配置 {} 个，默认内置中国大陆直连 + 国际备选）",
                        count
                    ))
                    .color(palette.text_secondary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary_button(ui, palette, "恢复默认", Some(IconKind::RefreshCw))
                        .clicked()
                    {
                        state.identity.reset_default_stun_turn();
                        state.show_toast("已恢复默认 STUN / TURN 节点列表");
                    }
                });
            });
            ui.add_space(6.0);
            ui.add_sized(
                vec2(ui.available_width(), 112.0),
                TextEdit::multiline(&mut state.identity.stun_turn_server)
                    .desired_rows(6)
                    .font(typography::font_mono_code())
                    .text_color(palette.text_primary),
            );
        });
}

fn render_backup_section(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    let inset_bg = if palette.is_dark {
        palette.input
    } else {
        palette.canvas
    };

    settings_card(ui, palette, "本地加密保险库文件", |ui| {
        settings_row(ui, |ui| {
            ui.label(typography::label("当前保险库路径").color(palette.text_primary));
            ui.add_space(6.0);
            Frame::new()
                .fill(inset_bg)
                .stroke(palette.stroke_subtle())
                .corner_radius(radius::sm())
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(
                        egui::Label::new(
                            typography::mono_code(
                                state.settings.vault_file_path.display().to_string(),
                            )
                            .color(palette.text_primary),
                        )
                        .wrap(),
                    );
                });
            ui.add_space(8.0);
            ui.label(
                typography::caption(format!(
                    "便携单文件模式（AES-256-GCM + Argon2id）· 当前共 {} 条凭证记录、{} 个标签分组",
                    state.vault.count_total(),
                    state.vault.tag_groups.len()
                ))
                .color(palette.text_secondary),
            );
            ui.add_space(10.0);
            if primary_button(ui, palette, "立即加密保存 (.kmvault)", Some(IconKind::ShieldCheck))
                .clicked()
            {
                match state.save_vault_to_disk() {
                    Ok(()) => state.show_toast("保险库已使用 AES-256-GCM 加密保存至本地"),
                    Err(err) => state.show_toast(format!("保存失败：{err}")),
                }
            }
        });
    });

    ui.add_space(18.0);

    settings_card(ui, palette, "加密备份导出与恢复", |ui| {
        settings_row(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(typography::label("导出加密备份包").color(palette.text_primary));
                    ui.label(
                        typography::caption("使用当前主密码生成独立加密 .kmvault 文件，适合离线冷备")
                            .color(palette.text_secondary),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary_button(ui, palette, "导出备份", Some(IconKind::Folder)).clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_title("导出 KeyMesh 加密备份包")
                            .set_file_name("keymesh-backup.kmvault")
                            .add_filter("KeyMesh 加密备份", &["kmvault", "kmv"])
                            .save_file()
                        {
                            match state.vault.save_encrypted(&path, &state.master_password) {
                                Ok(()) => state.show_toast("加密备份包已成功导出"),
                                Err(err) => state.show_toast(format!("导出失败：{err}")),
                            }
                        }
                    }
                });
            });
        });
        divider(ui, palette);

        settings_row(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(typography::label("从加密备份恢复").color(palette.text_primary));
                    ui.label(
                        typography::caption("使用当前主密码解密并载入历史 .kmvault 加密备份")
                            .color(palette.text_secondary),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary_button(ui, palette, "选择文件恢复", Some(IconKind::File)).clicked()
                    {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_title("选择要恢复的 KeyMesh 加密备份")
                            .add_filter("KeyMesh 加密备份", &["kmvault", "kmv", "json"])
                            .pick_file()
                        {
                            match VaultStore::load_encrypted(&path, &state.master_password) {
                                Ok(loaded) => {
                                    let n = loaded.count_total();
                                    state.vault = loaded;
                                    state.selected_record_id =
                                        state.vault.records.first().map(|r| r.id.clone());
                                    state.show_toast(format!("已成功恢复 {n} 条加密记录"));
                                }
                                Err(err) => state.show_toast(format!("恢复失败：{err}")),
                            }
                        }
                    }
                });
            });
        });
    });
}

fn render_about_summary_card(ui: &mut Ui, palette: &ThemePalette) {
    Frame::new()
        .fill(palette.surface)
        .stroke(palette.stroke_subtle())
        .corner_radius(radius::md())
        .inner_margin(Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover());
                ui.painter().rect(
                    icon_rect,
                    radius::md(),
                    palette.tint(palette.primary, if palette.is_dark { 36 } else { 24 }),
                    Stroke::new(1.0, palette.tint(palette.primary, 120)),
                    StrokeKind::Inside,
                );
                paint_icon(
                    ui.painter(),
                    Rect::from_center_size(icon_rect.center(), Vec2::splat(20.0)),
                    IconKind::ShieldCheck,
                    palette.primary,
                );

                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.horizontal(|ui| {
                        ui.label(
                            typography::section_title("KeyMesh v0.1.0")
                                .color(palette.text_primary),
                        );
                        shortcut_pill(ui, palette, "GPL-3.0 开源协议");
                        shortcut_pill(ui, palette, "Rust + egui · 零 Electron");
                    });
                    ui.label(
                        typography::caption(
                            "原生极低内存隐私工作台：本地 AES-256-GCM 密码保险库 + 无服务器 Tox P2P 端到端加密通讯与语音",
                        )
                        .color(palette.text_secondary),
                    );
                });
            });
        });
}

fn render_change_master_pw_modal(
    ctx: &egui::Context,
    state: &mut AppState,
    palette: &ThemePalette,
) {
    if !state.change_pw_modal_open {
        return;
    }

    let id_old = Id::new("km_chpw_old");
    let id_new = Id::new("km_chpw_new");
    let id_cfm = Id::new("km_chpw_cfm");
    let id_err = Id::new("km_chpw_err");

    let mut old_pw = ctx.data(|d| d.get_temp::<String>(id_old).unwrap_or_default());
    let mut new_pw = ctx.data(|d| d.get_temp::<String>(id_new).unwrap_or_default());
    let mut cfm_pw = ctx.data(|d| d.get_temp::<String>(id_cfm).unwrap_or_default());
    let mut err_msg = ctx.data(|d| d.get_temp::<Option<String>>(id_err).unwrap_or(None));

    let mut close = false;
    let mut save = false;

    Window::new("修改主密码")
        .id(Id::new("keymesh_change_master_pw_modal"))
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .default_width(360.0)
        .max_width(360.0)
        .frame(
            Frame::new()
                .fill(palette.surface)
                .stroke(palette.stroke_strong())
                .corner_radius(radius::lg())
                .inner_margin(Margin::same(20)),
        )
        .show(ctx, |ui| {
            ui.label(typography::caption("当前主密码").color(palette.text_secondary));
            ui.add_sized(
                vec2(ui.available_width(), 28.0),
                TextEdit::singleline(&mut old_pw)
                    .password(true)
                    .font(typography::font_mono_code()),
            );
            ui.add_space(8.0);

            ui.label(typography::caption("新主密码（至少 6 位）").color(palette.text_secondary));
            ui.add_sized(
                vec2(ui.available_width(), 28.0),
                TextEdit::singleline(&mut new_pw)
                    .password(true)
                    .font(typography::font_mono_code()),
            );
            ui.add_space(8.0);

            ui.label(typography::caption("确认新主密码").color(palette.text_secondary));
            ui.add_sized(
                vec2(ui.available_width(), 28.0),
                TextEdit::singleline(&mut cfm_pw)
                    .password(true)
                    .font(typography::font_mono_code()),
            );

            if let Some(ref e) = err_msg {
                ui.add_space(6.0);
                ui.label(typography::caption(e).color(palette.danger));
            }

            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary_button(ui, palette, "确认修改", Some(IconKind::Check)).clicked() {
                        save = true;
                    }
                    if secondary_button(ui, palette, "取消", None).clicked() {
                        close = true;
                    }
                });
            });
        });

    if save {
        if old_pw != state.master_password {
            err_msg = Some("当前主密码不正确".to_owned());
        } else if new_pw.chars().count() < 6 {
            err_msg = Some("新主密码长度至少 6 位".to_owned());
        } else if new_pw != cfm_pw {
            err_msg = Some("两次输入的新主密码不一致".to_owned());
        } else {
            state.master_password = new_pw.clone();
            if state.settings.vault_file_path.exists() {
                let _ = state.save_vault_to_disk();
            }
            state.show_toast("主密码已修改并重新加密保险库");
            close = true;
        }
    }

    if close {
        state.change_pw_modal_open = false;
        ctx.data_mut(|d| {
            d.remove::<String>(id_old);
            d.remove::<String>(id_new);
            d.remove::<String>(id_cfm);
            d.remove::<Option<String>>(id_err);
        });
    } else {
        ctx.data_mut(|d| {
            d.insert_temp(id_old, old_pw);
            d.insert_temp(id_new, new_pw);
            d.insert_temp(id_cfm, cfm_pw);
            d.insert_temp(id_err, err_msg);
        });
    }
}

fn render_tox_qr_modal(ctx: &egui::Context, state: &mut AppState, palette: &ThemePalette) {
    if !state.tox_qr_modal_open {
        return;
    }

    let mut close = false;
    let full_id = state.identity.tox_id();
    let qr = QrMatrix::encode_payload(&state.identity.qr_uri());

    Window::new("我的 Tox ID 二维码")
        .id(Id::new("keymesh_settings_tox_qr_modal"))
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .default_width(340.0)
        .max_width(340.0)
        .frame(
            Frame::new()
                .fill(palette.surface)
                .stroke(palette.stroke_strong())
                .corner_radius(radius::lg())
                .inner_margin(Margin::same(20)),
        )
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                Frame::new()
                    .fill(Color32::WHITE)
                    .stroke(palette.stroke_strong())
                    .corner_radius(radius::md())
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        paint_qr_matrix(ui, 180.0, qr.size, |x, y| qr.get(x, y));
                    });
                ui.add_space(12.0);
                Frame::new()
                    .fill(if palette.is_dark { palette.input } else { palette.canvas })
                    .stroke(palette.stroke_subtle())
                    .corner_radius(radius::sm())
                    .inner_margin(Margin::same(8))
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                typography::mono_sm(&full_id).color(palette.text_secondary),
                            )
                            .wrap(),
                        );
                    });
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if primary_button(ui, palette, "复制 Tox ID", Some(IconKind::Copy)).clicked() {
                        state.copy_plain(&full_id, "Tox ID");
                    }
                    if secondary_button(ui, palette, "关闭", None).clicked() {
                        close = true;
                    }
                });
            });
        });

    if close {
        state.tox_qr_modal_open = false;
    }
}

// =============================================================================
// 3. Tray Standby & Floating Overlays Preview (`_1` & `_2`)
// =============================================================================

/// Simulated Windows desktop tray standby preview (`_1` Incoming Call Bar & `_2` Tray Menu + Mini Call).
pub fn show_tray_standby_preview(
    ui: &mut egui::Ui,
    state: &mut AppState,
    palette: &ThemePalette,
) {
    let full_rect = ui.max_rect();
    let taskbar_h = 44.0;
    let variant = state.settings.tray_preview_variant;

    // Ephemeral interactive states for the preview simulation
    let id_ring_muted = Id::new("tray_preview_ring_muted");
    let id_mini_muted = Id::new("tray_preview_mini_muted");
    let id_mini_spk = Id::new("tray_preview_mini_spk");
    let id_menu_visible = Id::new("tray_preview_menu_visible");

    let mut ring_muted = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(id_ring_muted).unwrap_or(false));
    let mut mini_muted = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(id_mini_muted).unwrap_or(false));
    let mut mini_spk = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(id_mini_spk).unwrap_or(true));
    let mut menu_visible = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(id_menu_visible).unwrap_or(true));

    // 1. Top-Left Desktop Standby Pill + Quick Variant Switcher
    let top_bar_rect = Rect::from_min_size(
        pos2(full_rect.left() + 24.0, full_rect.top() + 20.0),
        vec2((full_rect.width() - 390.0).max(320.0), 84.0),
    );
    ui.scope_builder(UiBuilder::new().max_rect(top_bar_rect), |ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 10.0;

            // Status Pill matching `_1` & `_2`
            Frame::new()
                .fill(palette.surface)
                .stroke(palette.stroke_subtle())
                .corner_radius(radius::pill())
                .inner_margin(Margin::symmetric(12, 6))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let (dot_r, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                        ui.painter()
                            .circle_filled(dot_r.center(), 4.0, palette.security);
                        let hint = match variant {
                            TrayPreviewVariant::IncomingCallBar => {
                                "主窗口已关闭 · KeyMesh 仅在系统托盘极低内存待机"
                            }
                            TrayPreviewVariant::ContextMenuAndMiniCall => {
                                "主窗口已关闭 · 系统托盘右键菜单与极简悬浮通话小窗"
                            }
                        };
                        ui.label(typography::caption(hint).color(palette.text_secondary));
                    });
                });

            // Quick variant switcher pills
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if tray_switch_pill(
                    ui,
                    palette,
                    "来电横条",
                    variant == TrayPreviewVariant::IncomingCallBar,
                )
                .clicked()
                {
                    state.settings.tray_preview_variant = TrayPreviewVariant::IncomingCallBar;
                }
                if tray_switch_pill(
                    ui,
                    palette,
                    "托盘菜单与悬浮窗",
                    variant == TrayPreviewVariant::ContextMenuAndMiniCall,
                )
                .clicked()
                {
                    state.settings.tray_preview_variant =
                        TrayPreviewVariant::ContextMenuAndMiniCall;
                    menu_visible = true;
                }
                if tray_switch_pill(ui, palette, "返回主工作台", false).clicked() {
                    state.settings.layout_mode = LayoutViewportMode::Desktop;
                }
            });
        });
    });

    // 2. Variant-specific floating windows
    match variant {
        TrayPreviewVariant::IncomingCallBar => {
            render_tray_incoming_call_bar(
                ui,
                full_rect,
                taskbar_h,
                state,
                palette,
                &mut ring_muted,
            );
        }
        TrayPreviewVariant::ContextMenuAndMiniCall => {
            render_tray_floating_mini_call(
                ui,
                full_rect,
                state,
                palette,
                &mut mini_muted,
                &mut mini_spk,
            );
            if menu_visible {
                render_tray_context_menu(ui, full_rect, taskbar_h, state, palette);
            }
        }
    }

    // 3. Bottom OS Taskbar (44px high, `palette.sidebar`, top 1px border)
    let taskbar_rect = Rect::from_min_max(
        pos2(full_rect.left(), full_rect.bottom() - taskbar_h),
        full_rect.max,
    );
    ui.painter()
        .rect_filled(taskbar_rect, CornerRadius::ZERO, palette.sidebar);
    ui.painter().line_segment(
        [
            pos2(taskbar_rect.left(), taskbar_rect.top() + 0.5),
            pos2(taskbar_rect.right(), taskbar_rect.top() + 0.5),
        ],
        palette.stroke_subtle(),
    );

    let inner_taskbar = taskbar_rect.shrink2(vec2(16.0, 6.0));
    ui.scope_builder(UiBuilder::new().max_rect(inner_taskbar), |ui| {
        ui.horizontal_centered(|ui| {
            // Left: OS Start grid tile + workspace caption
            let (grid_rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
            if ui.is_rect_visible(grid_rect) {
                let p = ui.painter();
                p.rect(
                    grid_rect,
                    radius::sm(),
                    palette.surface,
                    palette.stroke_subtle(),
                    StrokeKind::Inside,
                );
                // Crisp 2×2 Start grid icon
                let c = grid_rect.center();
                let s = 4.5;
                let g = 1.5;
                for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    let r = Rect::from_center_size(
                        pos2(c.x + dx * (s * 0.5 + g), c.y + dy * (s * 0.5 + g)),
                        Vec2::splat(s),
                    );
                    p.rect_stroke(
                        r,
                        CornerRadius::same(1),
                        Stroke::new(1.2, palette.text_secondary),
                        StrokeKind::Inside,
                    );
                }
            }
            ui.add_space(4.0);
            let ws_label = match variant {
                TrayPreviewVariant::IncomingCallBar => "桌面工作区（无开启窗体）",
                TrayPreviewVariant::ContextMenuAndMiniCall => "桌面工作区（主窗体已关闭）",
            };
            ui.label(typography::caption(ws_label).color(palette.text_secondary));

            // Right: Highlighted KeyMesh Tray Button + Divider + Wi-Fi / Volume / Clock
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;

                let clock = match variant {
                    TrayPreviewVariant::IncomingCallBar => "14:25",
                    TrayPreviewVariant::ContextMenuAndMiniCall => "14:27",
                };
                ui.label(typography::mono_sm(clock).color(palette.text_primary));

                // Volume icon
                let (vol_r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                paint_icon(ui.painter(), vol_r, IconKind::Volume2, palette.text_secondary);

                // Wi-Fi vector icon
                let (wifi_r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                paint_wifi_icon(ui.painter(), wifi_r, palette.text_secondary);

                // Vertical hairline divider
                let (div_r, _) = ui.allocate_exact_size(vec2(1.0, 16.0), Sense::hover());
                ui.painter().line_segment(
                    [div_r.center_top(), div_r.center_bottom()],
                    palette.stroke_subtle(),
                );

                // Highlighted KeyMesh Tray Button
                let (tray_rect, tray_resp) =
                    ui.allocate_exact_size(vec2(98.0, 28.0), Sense::click());
                if ui.is_rect_visible(tray_rect) {
                    let p = ui.painter();
                    let border_c = if variant == TrayPreviewVariant::ContextMenuAndMiniCall {
                        palette.primary
                    } else {
                        palette.tint(palette.primary, 140)
                    };
                    p.rect(
                        tray_rect,
                        radius::sm(),
                        palette.surface_active,
                        Stroke::new(1.0, border_c),
                        StrokeKind::Inside,
                    );
                    let cy = tray_rect.center().y;
                    paint_icon(
                        p,
                        Rect::from_center_size(pos2(tray_rect.left() + 15.0, cy), Vec2::splat(15.0)),
                        IconKind::ShieldCheck,
                        palette.primary,
                    );
                    p.circle_filled(pos2(tray_rect.left() + 30.0, cy), 3.5, palette.security);
                    p.text(
                        pos2(tray_rect.left() + 40.0, cy),
                        Align2::LEFT_CENTER,
                        "KeyMesh",
                        typography::font_mono_sm(),
                        palette.text_primary,
                    );
                }
                if tray_resp
                    .on_hover_text("点击切换托盘右键菜单")
                    .clicked()
                {
                    if variant == TrayPreviewVariant::IncomingCallBar {
                        state.settings.tray_preview_variant =
                            TrayPreviewVariant::ContextMenuAndMiniCall;
                        menu_visible = true;
                    } else {
                        menu_visible = !menu_visible;
                    }
                }
            });
        });
    });

    ui.ctx().data_mut(|d| {
        d.insert_temp(id_ring_muted, ring_muted);
        d.insert_temp(id_mini_muted, mini_muted);
        d.insert_temp(id_mini_spk, mini_spk);
        d.insert_temp(id_menu_visible, menu_visible);
    });
}

fn render_tray_incoming_call_bar(
    ui: &mut Ui,
    full_rect: Rect,
    taskbar_h: f32,
    state: &mut AppState,
    palette: &ThemePalette,
    ring_muted: &mut bool,
) {
    let bar_w = 440.0_f32.min((full_rect.width() - 40.0).max(300.0));
    let bar_h = 72.0;
    let bar_rect = Rect::from_min_size(
        pos2(
            full_rect.right() - 20.0 - bar_w,
            full_rect.bottom() - taskbar_h - 18.0 - bar_h,
        ),
        vec2(bar_w, bar_h),
    );

    ui.scope_builder(UiBuilder::new().max_rect(bar_rect), |ui| {
        Frame::new()
            .fill(palette.surface)
            .stroke(palette.stroke_strong())
            .corner_radius(radius::lg())
            .inner_margin(Margin::same(spacing::CARD_PADDING as i8))
            .show(ui, |ui| {
                ui.set_width(bar_w - spacing::CARD_PADDING * 2.0);
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;

                    // Outer primary ring around circular avatar '王'
                    let (ring_rect, _) = ui.allocate_exact_size(Vec2::splat(46.0), Sense::hover());
                    if ui.is_rect_visible(ring_rect) {
                        ui.painter().circle_stroke(
                            ring_rect.center(),
                            22.5,
                            Stroke::new(1.0, palette.tint(palette.primary, 120)),
                        );
                        ui.painter()
                            .circle_filled(ring_rect.center(), 19.0, palette.primary);
                        ui.painter().text(
                            ring_rect.center(),
                            Align2::CENTER_CENTER,
                            "王",
                            typography::font_section_title(),
                            palette.on_accent,
                        );
                    }

                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.label(
                                typography::section_title("王芳").color(palette.text_primary),
                            );
                            e2e_micro_badge(ui, palette);
                        });
                        let subtitle = if *ring_muted {
                            "来电铃声已静音 · 等待接听"
                        } else {
                            "Tox 加密语音来电 · WebRTC"
                        };
                        ui.label(typography::caption(subtitle).color(palette.text_secondary));
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;

                        // Green pill "接听"
                        if pill_call_button(
                            ui,
                            palette.security,
                            palette.on_accent,
                            IconKind::Phone,
                            "接听",
                        )
                        .clicked()
                        {
                            state.settings.tray_preview_variant =
                                TrayPreviewVariant::ContextMenuAndMiniCall;
                            state.show_toast("已接听王芳的 Tox 加密语音通话");
                        }

                        // Red pill "拒绝"
                        if pill_call_button(
                            ui,
                            palette.danger,
                            palette.on_accent,
                            IconKind::PhoneOff,
                            "拒绝",
                        )
                        .clicked()
                        {
                            state.show_toast("已拒绝来电，继续托盘待机");
                        }

                        // Circular Mute Ring button
                        let (mute_r, mute_resp) =
                            ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
                        if ui.is_rect_visible(mute_r) {
                            let bg = if *ring_muted {
                                palette.surface_active
                            } else if mute_resp.hovered() {
                                palette.surface_hover
                            } else {
                                palette.input
                            };
                            ui.painter().rect(
                                mute_r,
                                radius::pill(),
                                bg,
                                palette.stroke_strong(),
                                StrokeKind::Inside,
                            );
                            paint_icon(
                                ui.painter(),
                                Rect::from_center_size(mute_r.center(), Vec2::splat(16.0)),
                                IconKind::VolumeX,
                                if *ring_muted {
                                    palette.warning
                                } else {
                                    palette.text_secondary
                                },
                            );
                        }
                        if mute_resp.on_hover_text("静音来电铃声").clicked() {
                            *ring_muted = !*ring_muted;
                        }
                    });
                });
            });
    });
}

fn render_tray_floating_mini_call(
    ui: &mut Ui,
    full_rect: Rect,
    state: &mut AppState,
    palette: &ThemePalette,
    mini_muted: &mut bool,
    mini_spk: &mut bool,
) {
    let win_w = 340.0_f32.min((full_rect.width() - 40.0).max(280.0));
    let win_rect = Rect::from_min_size(
        pos2(full_rect.right() - 20.0 - win_w, full_rect.top() + 20.0),
        vec2(win_w, 168.0),
    );

    ui.scope_builder(UiBuilder::new().max_rect(win_rect), |ui| {
        Frame::new()
            .fill(palette.surface)
            .stroke(palette.stroke_strong())
            .corner_radius(radius::lg())
            .inner_margin(Margin::ZERO)
            .show(ui, |ui| {
                ui.set_width(win_w);

                // Compact Title Bar
                Frame::new()
                    .fill(palette.sidebar)
                    .corner_radius(CornerRadius {
                        nw: 12,
                        ne: 12,
                        sw: 0,
                        se: 0,
                    })
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.set_width(win_w - 24.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 7.0;
                            let (dot_r, _) =
                                ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                            ui.painter()
                                .circle_filled(dot_r.center(), 4.0, palette.security);
                            ui.label(
                                typography::label_sm("Tox 加密通话中").color(palette.text_primary),
                            );
                            e2e_micro_badge(ui, palette);

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let (max_r, max_resp) =
                                    ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
                                if ui.is_rect_visible(max_r) {
                                    let bg = if max_resp.hovered() {
                                        palette.surface_hover
                                    } else {
                                        palette.surface
                                    };
                                    ui.painter().rect(
                                        max_r,
                                        radius::sm(),
                                        bg,
                                        palette.stroke_subtle(),
                                        StrokeKind::Inside,
                                    );
                                    paint_icon(
                                        ui.painter(),
                                        Rect::from_center_size(max_r.center(), Vec2::splat(13.0)),
                                        IconKind::Maximize2,
                                        if max_resp.hovered() {
                                            palette.text_primary
                                        } else {
                                            palette.text_secondary
                                        },
                                    );
                                }
                                if max_resp.on_hover_text("展开主工作台").clicked() {
                                    state.settings.layout_mode = LayoutViewportMode::Desktop;
                                }
                            });
                        });
                    });
                divider(ui, palette);

                // Caller & Live Duration Row + 4 green voice bars
                Frame::new()
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(win_w - 24.0);
                        ui.horizontal_centered(|ui| {
                            ui.spacing_mut().item_spacing.x = 12.0;
                            initial_avatar(ui, palette, '王', palette.primary, 40.0, true, None);

                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                ui.label(
                                    typography::section_title("王芳").color(palette.text_primary),
                                );
                                let sub = if *mini_muted {
                                    "01:24 · 麦克风已静音"
                                } else {
                                    "01:24 · WebRTC P2P"
                                };
                                ui.label(typography::mono_sm(sub).color(palette.text_secondary));
                            });

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                // 4 static green voice bars
                                let (bars_rect, _) =
                                    ui.allocate_exact_size(vec2(28.0, 20.0), Sense::hover());
                                if ui.is_rect_visible(bars_rect) {
                                    let heights = [8.0_f32, 16.0, 20.0, 12.0];
                                    let bar_c = if *mini_muted {
                                        palette.text_muted
                                    } else {
                                        palette.security
                                    };
                                    for (i, h) in heights.iter().enumerate() {
                                        let x = bars_rect.left() + (i as f32) * 7.5;
                                        let r = Rect::from_min_size(
                                            pos2(x, bars_rect.bottom() - h),
                                            vec2(4.0, *h),
                                        );
                                        ui.painter().rect_filled(r, radius::pill(), bar_c);
                                    }
                                }
                            });
                        });
                    });

                // Bottom Controls: 静音 | 扬声器 | 挂断
                Frame::new()
                    .inner_margin(Margin {
                        left: 12,
                        right: 12,
                        top: 0,
                        bottom: 12,
                    })
                    .show(ui, |ui| {
                        let inner_w = win_w - 24.0;
                        let gap = 8.0;
                        let hangup_w = 84.0;
                        let btn_w = ((inner_w - hangup_w - gap * 2.0) * 0.5).max(80.0);

                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;

                            if mini_call_ctrl_btn(
                                ui,
                                palette,
                                btn_w,
                                if *mini_muted {
                                    IconKind::MicOff
                                } else {
                                    IconKind::Mic
                                },
                                if *mini_muted { "已静音" } else { "静音" },
                                *mini_muted,
                                false,
                            )
                            .clicked()
                            {
                                *mini_muted = !*mini_muted;
                            }

                            if mini_call_ctrl_btn(
                                ui,
                                palette,
                                btn_w,
                                if *mini_spk {
                                    IconKind::Volume2
                                } else {
                                    IconKind::VolumeX
                                },
                                "扬声器",
                                !*mini_spk,
                                false,
                            )
                            .clicked()
                            {
                                *mini_spk = !*mini_spk;
                            }

                            if mini_call_ctrl_btn(
                                ui,
                                palette,
                                hangup_w,
                                IconKind::PhoneOff,
                                "挂断",
                                false,
                                true,
                            )
                            .clicked()
                            {
                                state.settings.tray_preview_variant =
                                    TrayPreviewVariant::IncomingCallBar;
                                state.show_toast("已挂断悬浮通话，返回托盘待机");
                            }
                        });
                    });
            });
    });
}

fn render_tray_context_menu(
    ui: &mut Ui,
    full_rect: Rect,
    taskbar_h: f32,
    state: &mut AppState,
    palette: &ThemePalette,
) {
    let menu_w = 236.0;
    let menu_h = 232.0;
    let menu_rect = Rect::from_min_size(
        pos2(
            (full_rect.right() - 78.0 - menu_w).max(full_rect.left() + 16.0),
            full_rect.bottom() - taskbar_h - 12.0 - menu_h,
        ),
        vec2(menu_w, menu_h),
    );

    let unread = state.messenger.total_unread();

    ui.scope_builder(UiBuilder::new().max_rect(menu_rect), |ui| {
        Frame::new()
            .fill(palette.surface)
            .stroke(palette.stroke_strong())
            .corner_radius(radius::md())
            .inner_margin(Margin::symmetric(0, 6))
            .show(ui, |ui| {
                ui.set_width(menu_w);

                // Header: KeyMesh · P2P 在线
                Frame::new()
                    .inner_margin(Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        ui.set_width(menu_w - 24.0);
                        ui.horizontal(|ui| {
                            ui.label(typography::label_sm("KeyMesh").color(palette.text_primary));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let online = state.identity.p2p_enabled;
                                let c = if online {
                                    palette.security
                                } else {
                                    palette.text_muted
                                };
                                ui.label(
                                    typography::mono_sm(if online {
                                        "P2P 在线"
                                    } else {
                                        "P2P 离线"
                                    })
                                    .color(c),
                                );
                                let (d, _) =
                                    ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
                                ui.painter().circle_filled(d.center(), 3.0, c);
                            });
                        });
                    });
                divider(ui, palette);
                ui.add_space(4.0);

                // Primary items
                if tray_menu_item(
                    ui,
                    palette,
                    IconKind::Layers,
                    palette.primary,
                    "打开主工作台",
                    palette.text_primary,
                    None,
                    None,
                )
                .clicked()
                {
                    state.settings.layout_mode = LayoutViewportMode::Desktop;
                }

                if tray_menu_item(
                    ui,
                    palette,
                    IconKind::Search,
                    palette.text_secondary,
                    "全局快启搜索",
                    palette.text_primary,
                    Some("Ctrl+K"),
                    None,
                )
                .clicked()
                {
                    state.settings.layout_mode = LayoutViewportMode::Desktop;
                    state.quick_launcher_open = true;
                    state.quick_launcher_selected = 0;
                }

                if tray_menu_item(
                    ui,
                    palette,
                    IconKind::MessageSquareLock,
                    palette.text_secondary,
                    "Tox 加密通讯",
                    palette.text_primary,
                    None,
                    Some(unread),
                )
                .clicked()
                {
                    state.settings.layout_mode = LayoutViewportMode::Desktop;
                    state.active_tab = NavTab::Messenger;
                }

                ui.add_space(4.0);
                divider(ui, palette);
                ui.add_space(4.0);

                if tray_menu_item(
                    ui,
                    palette,
                    IconKind::Lock,
                    palette.warning,
                    "立即锁定保险库",
                    palette.text_primary,
                    None,
                    None,
                )
                .clicked()
                {
                    state.lock_now();
                }

                if tray_menu_item(
                    ui,
                    palette,
                    IconKind::Power,
                    palette.danger,
                    "退出后台待机",
                    palette.danger,
                    None,
                    None,
                )
                .clicked()
                {
                    state.settings.layout_mode = LayoutViewportMode::Desktop;
                    state.show_toast("已退出托盘后台待机预览");
                }
            });
    });
}

#[allow(clippy::too_many_arguments)]
fn tray_menu_item(
    ui: &mut Ui,
    palette: &ThemePalette,
    icon: IconKind,
    icon_color: Color32,
    label: &str,
    label_color: Color32,
    shortcut: Option<&str>,
    badge: Option<u32>,
) -> Response {
    let w = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(w, 34.0), Sense::click());
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            ui.painter()
                .rect_filled(rect, CornerRadius::ZERO, palette.surface_hover);
        }
        let cy = rect.center().y;
        paint_icon(
            ui.painter(),
            Rect::from_center_size(pos2(rect.left() + 20.0, cy), Vec2::splat(16.0)),
            icon,
            icon_color,
        );
        ui.painter().text(
            pos2(rect.left() + 38.0, cy),
            Align2::LEFT_CENTER,
            label,
            typography::font_body(),
            label_color,
        );

        if let Some(keys) = shortcut {
            let right_rect =
                Rect::from_min_max(pos2(rect.right() - 74.0, rect.top()), pos2(rect.right() - 10.0, rect.bottom()));
            ui.scope_builder(UiBuilder::new().max_rect(right_rect), |ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    shortcut_pill(ui, palette, keys);
                });
            });
        } else if let Some(count) = badge {
            if count > 0 {
                let right_rect = Rect::from_min_max(
                    pos2(rect.right() - 48.0, rect.top()),
                    pos2(rect.right() - 10.0, rect.bottom()),
                );
                ui.scope_builder(UiBuilder::new().max_rect(right_rect), |ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        numeric_badge(ui, palette, count);
                    });
                });
            }
        }
    }
    response
}

fn e2e_micro_badge(ui: &mut Ui, palette: &ThemePalette) {
    Frame::new()
        .fill(if palette.is_dark {
            palette.input
        } else {
            palette.canvas
        })
        .stroke(palette.stroke_subtle())
        .corner_radius(radius::xs())
        .inner_margin(Margin::symmetric(5, 1))
        .show(ui, |ui| {
            ui.label(typography::mono_sm("E2E").color(palette.security));
        });
}

fn pill_call_button(
    ui: &mut Ui,
    bg: Color32,
    fg: Color32,
    icon: IconKind,
    label: &str,
) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), typography::font_label_sm(), fg);
    let content_w = 14.0 + 5.0 + galley.size().x;
    let (rect, response) =
        ui.allocate_exact_size(vec2((content_w + 22.0).max(66.0), 32.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if response.is_pointer_button_down_on() {
            bg.linear_multiply(0.84)
        } else if response.hovered() {
            bg.linear_multiply(0.92)
        } else {
            bg
        };
        let p = ui.painter();
        p.rect_filled(rect, radius::pill(), fill);
        let start_x = rect.center().x - content_w * 0.5;
        let cy = rect.center().y;
        paint_icon(
            p,
            Rect::from_center_size(pos2(start_x + 7.0, cy), Vec2::splat(13.0)),
            icon,
            fg,
        );
        p.galley(pos2(start_x + 19.0, cy - galley.size().y * 0.5), galley, fg);
    }
    response
}

fn mini_call_ctrl_btn(
    ui: &mut Ui,
    palette: &ThemePalette,
    width: f32,
    icon: IconKind,
    label: &str,
    active: bool,
    danger: bool,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 32.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let (bg, border, fg) = if danger {
            let fill = if response.hovered() {
                palette.danger.linear_multiply(0.9)
            } else {
                palette.danger
            };
            (fill, Stroke::NONE, palette.on_accent)
        } else {
            let fill = if active {
                palette.surface_active
            } else if response.hovered() {
                palette.surface_hover
            } else {
                palette.input
            };
            let fg = if active {
                palette.warning
            } else {
                palette.text_primary
            };
            (fill, palette.stroke_strong(), fg)
        };
        let p = ui.painter();
        p.rect(rect, radius::sm(), bg, border, StrokeKind::Inside);

        let galley = p.layout_no_wrap(label.to_owned(), typography::font_label_sm(), fg);
        let content_w = 14.0 + 5.0 + galley.size().x;
        let start_x = rect.center().x - content_w * 0.5;
        let cy = rect.center().y;
        paint_icon(
            p,
            Rect::from_center_size(pos2(start_x + 7.0, cy), Vec2::splat(13.0)),
            icon,
            fg,
        );
        p.galley(pos2(start_x + 19.0, cy - galley.size().y * 0.5), galley, fg);
    }
    response
}

fn tray_switch_pill(
    ui: &mut Ui,
    palette: &ThemePalette,
    label: &str,
    active: bool,
) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), typography::font_label_sm(), palette.text_primary);
    let (rect, response) =
        ui.allocate_exact_size(vec2(galley.size().x + 20.0, 26.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let (bg, border, fg) = if active {
            (palette.primary, Stroke::NONE, palette.on_accent)
        } else if response.hovered() {
            (palette.surface_hover, palette.stroke_strong(), palette.text_primary)
        } else {
            (palette.surface, palette.stroke_subtle(), palette.text_secondary)
        };
        ui.painter()
            .rect(rect, radius::pill(), bg, border, StrokeKind::Inside);
        ui.painter().galley(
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

/// Paint a crisp monochrome Wi-Fi icon for the simulated OS taskbar.
fn paint_wifi_icon(painter: &egui::Painter, rect: Rect, color: Color32) {
    let cx = rect.center().x;
    let cy = rect.bottom() - 3.5;
    let stroke = Stroke::new(1.4, color);
    painter.circle_filled(pos2(cx, cy), 1.3, color);
    for r in [4.2_f32, 7.6] {
        let steps = 8;
        let mut pts = Vec::with_capacity(steps + 1);
        let start = -std::f32::consts::FRAC_PI_2 - 0.72;
        let end = -std::f32::consts::FRAC_PI_2 + 0.72;
        for i in 0..=steps {
            let a = start + (end - start) * (i as f32 / steps as f32);
            pts.push(pos2(cx + r * a.cos(), cy + r * a.sin()));
        }
        painter.line(pts, stroke);
    }
}
