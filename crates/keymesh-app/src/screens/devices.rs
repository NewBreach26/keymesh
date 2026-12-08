//! Device Sync & P2P Mesh screens (D5 desktop & M5 mobile).
//!
//! Faithfully implements the Stitch `p2p_d5` / `p2p_light` (desktop) and `m5` / `light_5` (mobile)
//! screens in both Dark and Light themes with 1px hairline borders, tonal hierarchy, zero shadows,
//! and live `QrMatrix` pairing codes.

use egui::{
    Align, Align2, Color32, CornerRadius, Frame, Id, Key, Layout, Margin, Rect, Response, Sense,
    Stroke, StrokeKind, TextEdit, Ui, Vec2, Window, pos2, vec2,
};
use keymesh_core::QrMatrix;
use keymesh_net::{DeviceOs, PairedDevice, SyncState};

use crate::icons::{IconKind, paint_icon};
use crate::state::AppState;
use crate::theme::{ThemePalette, radius, spacing, typography};
use crate::widgets::{
    divider, paint_qr_matrix, primary_button, progress_bar_thin, secondary_button,
};

const D5_PAIRING_HIDDEN_KEY: &str = "keymesh_d5_pairing_panel_hidden";

/// Map a device OS to its monochrome vector icon.
fn os_icon(os: DeviceOs) -> IconKind {
    match os {
        DeviceOs::Windows => IconKind::Monitor,
        DeviceOs::MacOs => IconKind::Laptop,
        DeviceOs::Linux => IconKind::Terminal,
        DeviceOs::Android | DeviceOs::Ios => IconKind::Smartphone,
    }
}

/// Draw a subtle rounded icon tile (`size × size`).
fn paint_icon_tile(
    ui: &mut Ui,
    bg: Color32,
    border: Color32,
    icon: IconKind,
    icon_color: Color32,
    size: f32,
    icon_size: f32,
    cr: CornerRadius,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.rect(rect, cr, bg, Stroke::new(1.0, border), StrokeKind::Inside);
        paint_icon(
            painter,
            Rect::from_center_size(rect.center(), Vec2::splat(icon_size)),
            icon,
            icon_color,
        );
    }
}

/// Compact subtle action button used for `"解绑"` (turns danger on hover).
fn unbind_button(ui: &mut Ui, palette: &ThemePalette) -> Response {
    let label = "解绑";
    let font = typography::font_label_sm();
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, palette.text_secondary);
    let desired = vec2((galley.size().x + 24.0).max(52.0), 28.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        let bg = if response.is_pointer_button_down_on() {
            palette.surface_active
        } else if hovered {
            palette.surface_hover
        } else if palette.is_dark {
            palette.input
        } else {
            palette.canvas
        };
        let border = if hovered {
            palette.tint(palette.danger, 140)
        } else {
            palette.border_subtle
        };
        let fg = if hovered {
            palette.danger
        } else {
            palette.text_secondary
        };
        let painter = ui.painter();
        painter.rect(rect, radius::sm(), bg, Stroke::new(1.0, border), StrokeKind::Inside);
        let text_pos = pos2(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        );
        painter.galley(text_pos, galley, fg);
    }
    response
}

/// Full-width styled action button for the QR pairing card.
fn full_width_card_button(
    ui: &mut Ui,
    palette: &ThemePalette,
    label: &str,
    icon: IconKind,
    primary: bool,
) -> Response {
    let w = ui.available_width().max(120.0);
    let h = 34.0;
    let (rect, response) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    if ui.is_rect_visible(rect) {
        let (bg, border, fg) = if primary {
            let fill = if response.is_pointer_button_down_on() || response.hovered() {
                palette.primary_hover
            } else {
                palette.primary
            };
            (fill, Stroke::NONE, palette.on_accent)
        } else {
            let fill = if response.is_pointer_button_down_on() || response.hovered() {
                palette.surface_active
            } else {
                palette.surface_hover
            };
            (fill, palette.stroke_strong(), palette.text_primary)
        };
        let painter = ui.painter();
        painter.rect(rect, radius::sm(), bg, border, StrokeKind::Inside);

        let font = typography::font_label();
        let galley = painter.layout_no_wrap(label.to_owned(), font, fg);
        let icon_w = 14.0;
        let gap = 6.0;
        let total_w = icon_w + gap + galley.size().x;
        let start_x = rect.center().x - total_w * 0.5;
        let cy = rect.center().y;
        paint_icon(
            painter,
            Rect::from_center_size(pos2(start_x + icon_w * 0.5, cy), Vec2::splat(14.0)),
            icon,
            fg,
        );
        painter.galley(
            pos2(start_x + icon_w + gap, cy - galley.size().y * 0.5),
            galley,
            fg,
        );
    }
    response
}

/// Draw a small circular status dot (`diameter = radius * 2`).
fn status_dot(ui: &mut Ui, color: Color32, r: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(r * 2.0 + 2.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().circle_filled(rect.center(), r, color);
    }
}

/// Render the cached/live black-on-white QR matrix inside a crisp bordered white card.
fn render_qr_box(ui: &mut Ui, palette: &ThemePalette, payload: &str, qr_size_px: f32) {
    let qr = QrMatrix::encode_payload(payload);
    Frame::new()
        .fill(Color32::WHITE)
        .stroke(Stroke::new(
            1.0,
            if palette.is_dark {
                palette.border_strong
            } else {
                palette.border_subtle
            },
        ))
        .corner_radius(radius::md())
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            paint_qr_matrix(ui, qr_size_px, qr.size, |x, y| qr.get(x, y));
        });
}

/// Desktop Device Sync & Mesh screen (D5: `p2p_d5` / `p2p_light`).
pub fn show_desktop(ui: &mut egui::Ui, state: &mut AppState, palette: &ThemePalette) {
    let hidden_id = Id::new(D5_PAIRING_HIDDEN_KEY);
    let mut panel_hidden = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(hidden_id).unwrap_or(false));

    // If pairing_modal_open was explicitly enabled elsewhere, ensure the right card is shown.
    if state.pairing_modal_open && panel_hidden {
        panel_hidden = false;
        ui.ctx().data_mut(|d| d.insert_temp(hidden_id, false));
    }

    let avail_w = ui.available_width();
    let show_right_qr = !panel_hidden && avail_w >= 760.0;

    egui::ScrollArea::vertical()
        .id_salt("devices_d5_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let pad = spacing::SECTION_GAP;
            let inner_avail = (ui.available_width() - pad * 2.0).max(320.0);
            let content_w = inner_avail.min(1080.0);
            let side_pad = ((ui.available_width() - content_w) * 0.5).max(pad);

            Frame::new()
                .inner_margin(Margin {
                    left: side_pad as i8,
                    right: side_pad as i8,
                    top: pad as i8,
                    bottom: pad as i8,
                })
                .show(ui, |ui| {
                    ui.set_width(content_w);

                    if show_right_qr {
                        let gap = 24.0;
                        let qr_w = 360.0;
                        let left_w = (content_w - qr_w - gap).max(360.0);

                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;

                            // Left column: Device Management
                            ui.allocate_ui_with_layout(
                                vec2(left_w, 0.0),
                                Layout::top_down(Align::LEFT),
                                |ui| {
                                    ui.set_width(left_w);
                                    render_desktop_left_column(
                                        ui,
                                        state,
                                        palette,
                                        hidden_id,
                                        &mut panel_hidden,
                                    );
                                },
                            );

                            // Right column: 360px "配对新设备" QR Card
                            ui.allocate_ui_with_layout(
                                vec2(qr_w, 0.0),
                                Layout::top_down(Align::LEFT),
                                |ui| {
                                    ui.set_width(qr_w);
                                    render_desktop_pairing_card(
                                        ui,
                                        state,
                                        palette,
                                        hidden_id,
                                        &mut panel_hidden,
                                    );
                                },
                            );
                        });
                    } else {
                        render_desktop_left_column(
                            ui,
                            state,
                            palette,
                            hidden_id,
                            &mut panel_hidden,
                        );
                        if !panel_hidden {
                            ui.add_space(16.0);
                            render_desktop_pairing_card(
                                ui,
                                state,
                                palette,
                                hidden_id,
                                &mut panel_hidden,
                            );
                        }
                    }
                });
        });

    // Secondary confirm dialog for unbinding a paired device
    render_unbind_confirm_modal(ui.ctx(), state, palette);
}

fn render_desktop_left_column(
    ui: &mut Ui,
    state: &mut AppState,
    palette: &ThemePalette,
    hidden_id: Id,
    panel_hidden: &mut bool,
) {
    // 1. Header
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(
                typography::page_title("我的多端设备 (无服务器 P2P 同步)")
                    .color(palette.text_primary),
            );
            ui.label(
                typography::body("设备间通过 Tox 端到端加密直连同步，不经过任何中心服务器")
                    .color(palette.text_secondary),
            );
        });

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if primary_button(ui, palette, "配对新设备", Some(IconKind::Plus)).clicked() {
                *panel_hidden = false;
                state.pairing_modal_open = true;
                ui.ctx().data_mut(|d| d.insert_temp(hidden_id, false));
                if state.mesh.pairing.is_expired() {
                    state.mesh.refresh_pairing_qr();
                }
            }
        });
    });

    ui.add_space(12.0);
    divider(ui, palette);
    ui.add_space(16.0);

    // 2. Current Device Summary Card
    Frame::new()
        .fill(palette.surface)
        .stroke(palette.stroke_subtle())
        .corner_radius(radius::md())
        .inner_margin(Margin::same(spacing::PANEL_PADDING as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;

                let tile_bg = if palette.is_dark {
                    palette.surface_active
                } else {
                    palette.canvas
                };
                paint_icon_tile(
                    ui,
                    tile_bg,
                    palette.border_strong,
                    os_icon(state.mesh.current_device_os),
                    palette.primary,
                    40.0,
                    20.0,
                    radius::md(),
                );

                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    if state.renaming_device {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let resp = ui.add_sized(
                                vec2(190.0, 26.0),
                                TextEdit::singleline(&mut state.rename_device_draft)
                                    .font(typography::font_body())
                                    .text_color(palette.text_primary),
                            );
                            let enter = resp.lost_focus()
                                && ui.input(|i| i.key_pressed(Key::Enter));
                            if enter || primary_button(ui, palette, "保存", None).clicked() {
                                let name = state.rename_device_draft.clone();
                                match state.mesh.rename_current_device(&name) {
                                    Ok(()) => {
                                        state.renaming_device = false;
                                        state.show_toast("当前设备名称已更新");
                                    }
                                    Err(_) => {
                                        state.show_toast("设备名称不能为空");
                                    }
                                }
                            }
                            if secondary_button(ui, palette, "取消", None).clicked() {
                                state.renaming_device = false;
                                state.rename_device_draft =
                                    state.mesh.current_device_name.clone();
                            }
                        });
                    } else {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            ui.label(
                                typography::section_title(format!(
                                    "当前设备：{}",
                                    state.mesh.current_device_name
                                ))
                                .color(palette.text_primary),
                            );
                            let (pencil_rect, pencil_resp) =
                                ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                            if ui.is_rect_visible(pencil_rect) {
                                if pencil_resp.hovered() {
                                    ui.painter().rect_filled(
                                        pencil_rect,
                                        radius::xs(),
                                        palette.surface_hover,
                                    );
                                }
                                let fg = if pencil_resp.hovered() {
                                    palette.text_primary
                                } else {
                                    palette.text_secondary
                                };
                                paint_icon(
                                    ui.painter(),
                                    Rect::from_center_size(
                                        pencil_rect.center(),
                                        Vec2::splat(13.0),
                                    ),
                                    IconKind::Pencil,
                                    fg,
                                );
                            }
                            if pencil_resp.on_hover_text("重命名当前设备").clicked() {
                                state.renaming_device = true;
                                state.rename_device_draft =
                                    state.mesh.current_device_name.clone();
                            }
                        });
                    }

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let connected = state.mesh.current_connected && state.identity.p2p_enabled;
                        let dot_color = if connected {
                            palette.security
                        } else {
                            palette.text_muted
                        };
                        status_dot(ui, dot_color, 3.5);
                        let status_text = if !state.identity.p2p_enabled {
                            "Tox P2P 已关闭 · 离线模式"
                        } else if state.mesh.auto_sync {
                            "已连接 Tox DHT · 自动同步已开启"
                        } else {
                            "已连接 Tox DHT · 手动同步模式"
                        };
                        let text_color = if connected {
                            if palette.is_dark {
                                palette.security
                            } else {
                                palette.text_secondary
                            }
                        } else {
                            palette.text_muted
                        };
                        ui.label(typography::label_sm(status_text).color(text_color));
                    });
                });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary_button(ui, palette, "立即全量同步", Some(IconKind::RefreshCw))
                        .clicked()
                    {
                        state.mesh.trigger_full_sync();
                        state.show_toast("已启动在线设备的全量 P2P 加密同步");
                    }
                });
            });
        });

    ui.add_space(18.0);

    // 3. Paired Devices List
    ui.label(
        typography::label_sm(format!("已配对设备 ({})", state.mesh.devices.len()))
            .color(palette.text_secondary),
    );
    ui.add_space(10.0);

    let devices: Vec<PairedDevice> = state.mesh.devices.clone();
    if devices.is_empty() {
        Frame::new()
            .fill(palette.surface)
            .stroke(palette.stroke_subtle())
            .corner_radius(radius::md())
            .inner_margin(Margin::same(20))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    ui.label(
                        typography::body("暂无已配对设备，请使用右侧二维码扫码接入新设备。")
                            .color(palette.text_secondary),
                    );
                });
            });
    } else {
        for dev in &devices {
            render_desktop_device_card(ui, state, palette, dev);
            ui.add_space(10.0);
        }
    }
}

fn render_desktop_device_card(
    ui: &mut Ui,
    state: &mut AppState,
    palette: &ThemePalette,
    dev: &PairedDevice,
) {
    let icon_bg = if palette.is_dark {
        palette.input
    } else {
        palette.canvas
    };
    let icon_fg = match dev.sync_state {
        SyncState::Syncing { .. } => palette.security,
        SyncState::Synced => palette.text_primary,
        SyncState::Offline => palette.text_secondary,
    };

    Frame::new()
        .fill(palette.surface)
        .stroke(palette.stroke_subtle())
        .corner_radius(radius::md())
        .inner_margin(Margin::same(spacing::PANEL_PADDING as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;

                paint_icon_tile(
                    ui,
                    icon_bg,
                    palette.border_subtle,
                    os_icon(dev.os),
                    icon_fg,
                    40.0,
                    20.0,
                    radius::md(),
                );

                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        ui.label(typography::label(&dev.name).color(palette.text_primary));

                        match dev.sync_state {
                            SyncState::Synced => {
                                status_dot(ui, palette.security, 3.0);
                                let c = if palette.is_dark {
                                    palette.security
                                } else {
                                    palette.text_secondary
                                };
                                ui.label(typography::label_sm("在线 · 已同步").color(c));
                            }
                            SyncState::Offline => {
                                status_dot(ui, palette.text_muted, 3.0);
                                ui.label(
                                    typography::label_sm("离线").color(palette.text_secondary),
                                );
                            }
                            SyncState::Syncing { done, total } => {
                                status_dot(ui, palette.security, 3.0);
                                let c = if palette.is_dark {
                                    palette.security
                                } else {
                                    palette.text_secondary
                                };
                                ui.label(
                                    typography::label_sm(format!(
                                        "在线 · 正在同步 {done}/{total} 条记录..."
                                    ))
                                    .color(c),
                                );
                            }
                        }
                    });

                    let subtitle = match dev.sync_state {
                        SyncState::Syncing { .. } => "Tox P2P 加密通道传输中".to_owned(),
                        _ => format!("最后同步：{}", dev.last_seen),
                    };
                    ui.label(typography::caption(subtitle).color(palette.text_secondary));
                });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if unbind_button(ui, palette).clicked() {
                        state.unbind_confirm_device_id = Some(dev.id.clone());
                    }
                });
            });

            if let SyncState::Syncing { done, total } = dev.sync_state {
                ui.add_space(10.0);
                let frac = if total == 0 {
                    1.0
                } else {
                    (done as f32 / total as f32).clamp(0.0, 1.0)
                };
                progress_bar_thin(ui, palette, frac, palette.security);
            }
        });
}

fn render_desktop_pairing_card(
    ui: &mut Ui,
    state: &mut AppState,
    palette: &ThemePalette,
    hidden_id: Id,
    panel_hidden: &mut bool,
) {
    let inset_bg = if palette.is_dark {
        palette.input
    } else {
        palette.canvas
    };

    Frame::new()
        .fill(palette.surface)
        .stroke(palette.stroke_strong())
        .corner_radius(radius::lg())
        .inner_margin(Margin::same(spacing::PANEL_PADDING as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());

            // Card Header
            ui.horizontal(|ui| {
                ui.label(typography::section_title("配对新设备").color(palette.text_primary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (close_rect, close_resp) =
                        ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
                    if ui.is_rect_visible(close_rect) {
                        if close_resp.hovered() {
                            ui.painter().rect_filled(
                                close_rect,
                                radius::sm(),
                                palette.surface_hover,
                            );
                        }
                        let fg = if close_resp.hovered() {
                            palette.text_primary
                        } else {
                            palette.text_secondary
                        };
                        paint_icon(
                            ui.painter(),
                            Rect::from_center_size(close_rect.center(), Vec2::splat(14.0)),
                            IconKind::X,
                            fg,
                        );
                    }
                    if close_resp.on_hover_text("隐藏配对卡片").clicked() {
                        *panel_hidden = true;
                        state.pairing_modal_open = false;
                        ui.ctx().data_mut(|d| d.insert_temp(hidden_id, true));
                    }
                });
            });

            ui.add_space(12.0);

            // Real crisp 180×180 black-on-white QR code
            ui.vertical_centered(|ui| {
                render_qr_box(ui, palette, &state.mesh.pairing.qr_payload, 180.0);
            });

            ui.add_space(14.0);

            // 3-step instructions box
            Frame::new()
                .fill(inset_bg)
                .stroke(palette.stroke_subtle())
                .corner_radius(radius::sm())
                .inner_margin(Margin::same(spacing::CARD_PADDING as i8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 5.0;
                    ui.label(
                        typography::body("1. 在手机或其他电脑打开 KeyMesh")
                            .color(palette.text_secondary),
                    );
                    ui.label(typography::body("2. 扫描此二维码").color(palette.text_secondary));
                    ui.label(
                        typography::body("3. 输入相同主密码完成验证").color(palette.text_secondary),
                    );
                });

            ui.add_space(10.0);

            // Monospace pairing code & countdown box
            Frame::new()
                .fill(inset_bg)
                .stroke(palette.stroke_subtle())
                .corner_radius(radius::sm())
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            typography::mono_sm(&state.mesh.pairing.pairing_code)
                                .color(palette.text_primary),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if state.mesh.pairing.is_expired() {
                                ui.label(
                                    typography::mono_sm("已过期").color(palette.danger),
                                );
                            } else {
                                let cd_text = format!(
                                    "有效期剩余 {}",
                                    state.mesh.pairing_countdown_label()
                                );
                                let cd_color = if palette.is_dark {
                                    palette.warning
                                } else {
                                    palette.text_secondary
                                };
                                ui.label(typography::mono_sm(cd_text).color(cd_color));
                                status_dot(ui, palette.warning, 3.0);
                            }
                        });
                    });
                });

            ui.add_space(12.0);

            // Refresh QR button
            if full_width_card_button(ui, palette, "刷新二维码", IconKind::RefreshCw, false)
                .clicked()
            {
                state.mesh.refresh_pairing_qr();
                state.show_toast("已生成新的配对二维码");
            }

            ui.add_space(8.0);

            // Simulated QR scan completion button
            if full_width_card_button(ui, palette, "模拟扫码接入", IconKind::ScanLine, true)
                .clicked()
            {
                match state.mesh.complete_qr_pairing() {
                    Ok(_) => {
                        state.show_toast("新设备扫码验证通过，已开始端到端加密同步");
                    }
                    Err(_) => {
                        state.show_toast("当前配对二维码已过期，请先刷新二维码");
                    }
                }
            }
        });
}

fn render_unbind_confirm_modal(ctx: &egui::Context, state: &mut AppState, palette: &ThemePalette) {
    let Some(target_id) = state.unbind_confirm_device_id.clone() else {
        return;
    };
    let dev_name = state
        .mesh
        .device(&target_id)
        .map(|d| d.name.clone())
        .unwrap_or_else(|| target_id.clone());

    let mut close = false;
    let mut confirm = false;

    Window::new("确认解绑设备")
        .id(Id::new("keymesh_unbind_device_modal"))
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
            ui.label(
                typography::body(format!(
                    "解绑后，设备「{dev_name}」将断开 Tox P2P 加密同步连接，不再同步后续保险库更新。"
                ))
                .color(palette.text_secondary),
            );
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if crate::widgets::danger_button(ui, palette, "确认解绑", Some(IconKind::Trash))
                        .clicked()
                    {
                        confirm = true;
                    }
                    if secondary_button(ui, palette, "取消", None).clicked() {
                        close = true;
                    }
                });
            });
        });

    if confirm {
        if state.mesh.unbind_device(&target_id).is_ok() {
            state.show_toast(format!("已解绑设备「{dev_name}」"));
        }
        state.unbind_confirm_device_id = None;
    } else if close {
        state.unbind_confirm_device_id = None;
    }
}

/// Mobile Device Sync & Pairing screen (M5: `m5` / `light_5`).
pub fn show_mobile(ui: &mut egui::Ui, state: &mut AppState, palette: &ThemePalette) {
    let inset_bg = if palette.is_dark {
        palette.input
    } else {
        palette.canvas
    };

    egui::ScrollArea::vertical()
        .id_salt("devices_m5_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Frame::new()
                .inner_margin(Margin {
                    left: 16,
                    right: 16,
                    top: 14,
                    bottom: 20,
                })
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());

                    // 1. Top App Bar
                    ui.horizontal(|ui| {
                        ui.label(typography::page_title("我的设备").color(palette.text_primary));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if primary_button(ui, palette, "扫码配对", Some(IconKind::Plus))
                                .clicked()
                            {
                                state.pairing_modal_open = !state.pairing_modal_open;
                            }
                        });
                    });

                    ui.add_space(12.0);

                    // 2. Green Sync Status Banner
                    Frame::new()
                        .fill(palette.surface)
                        .stroke(palette.stroke_subtle())
                        .corner_radius(radius::md())
                        .inner_margin(Margin::same(spacing::CARD_PADDING as i8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                let dot_c = if state.identity.p2p_enabled {
                                    palette.security
                                } else {
                                    palette.text_muted
                                };
                                status_dot(ui, dot_c, 3.5);
                                ui.label(
                                    typography::label_sm(
                                        "无服务器 P2P 同步已启用 · 48 条记录已同步",
                                    )
                                    .color(palette.text_primary),
                                );
                            });
                        });

                    ui.add_space(12.0);

                    // 3. Device Cards (Current device + paired devices)
                    // Current device card (highlighted with "本机" pill matching M5)
                    Frame::new()
                        .fill(palette.surface)
                        .stroke(palette.stroke_subtle())
                        .corner_radius(radius::md())
                        .inner_margin(Margin::same(spacing::CARD_PADDING as i8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                paint_icon_tile(
                                    ui,
                                    inset_bg,
                                    palette.border_subtle,
                                    IconKind::Smartphone,
                                    palette.security,
                                    36.0,
                                    18.0,
                                    radius::sm(),
                                );
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.label(
                                        typography::label("当前设备：Pixel 9 (Android)")
                                            .color(palette.text_primary),
                                    );
                                    let sub_c = if palette.is_dark {
                                        palette.security
                                    } else {
                                        palette.text_secondary
                                    };
                                    ui.label(
                                        typography::caption("本机 · Tox DHT 已连接").color(sub_c),
                                    );
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    Frame::new()
                                        .fill(palette.surface_active)
                                        .stroke(palette.stroke_strong())
                                        .corner_radius(radius::xs())
                                        .inner_margin(Margin::symmetric(8, 2))
                                        .show(ui, |ui| {
                                            ui.label(
                                                typography::label_sm("本机")
                                                    .color(palette.text_primary),
                                            );
                                        });
                                });
                            });
                        });

                    ui.add_space(8.0);

                    // Desktop host + paired devices
                    // Show workstation first (matching M5), then remaining paired devices excluding duplicate Pixel 9
                    Frame::new()
                        .fill(palette.surface)
                        .stroke(palette.stroke_subtle())
                        .corner_radius(radius::md())
                        .inner_margin(Margin::same(spacing::CARD_PADDING as i8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                paint_icon_tile(
                                    ui,
                                    inset_bg,
                                    palette.border_subtle,
                                    os_icon(state.mesh.current_device_os),
                                    palette.primary,
                                    36.0,
                                    18.0,
                                    radius::sm(),
                                );
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.label(
                                        typography::label(&state.mesh.current_device_name)
                                            .color(palette.text_primary),
                                    );
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 5.0;
                                        status_dot(ui, palette.security, 2.8);
                                        let c = if palette.is_dark {
                                            palette.security
                                        } else {
                                            palette.text_secondary
                                        };
                                        ui.label(typography::caption("在线 · 刚刚同步").color(c));
                                    });
                                });
                            });
                        });

                    let other_devices: Vec<PairedDevice> = state
                        .mesh
                        .devices
                        .iter()
                        .filter(|d| d.id != "dev-pixel")
                        .cloned()
                        .collect();

                    for dev in &other_devices {
                        ui.add_space(8.0);
                        Frame::new()
                            .fill(palette.surface)
                            .stroke(palette.stroke_subtle())
                            .corner_radius(radius::md())
                            .inner_margin(Margin::same(spacing::CARD_PADDING as i8))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 10.0;
                                    let icon_c = match dev.sync_state {
                                        SyncState::Syncing { .. } => palette.security,
                                        SyncState::Synced => palette.text_primary,
                                        SyncState::Offline => palette.text_secondary,
                                    };
                                    paint_icon_tile(
                                        ui,
                                        inset_bg,
                                        palette.border_subtle,
                                        os_icon(dev.os),
                                        icon_c,
                                        36.0,
                                        18.0,
                                        radius::sm(),
                                    );
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            typography::label(&dev.name)
                                                .color(palette.text_primary),
                                        );
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 5.0;
                                            match dev.sync_state {
                                                SyncState::Synced => {
                                                    status_dot(ui, palette.security, 2.8);
                                                    let c = if palette.is_dark {
                                                        palette.security
                                                    } else {
                                                        palette.text_secondary
                                                    };
                                                    ui.label(
                                                        typography::caption(format!(
                                                            "在线 · {}",
                                                            dev.last_seen
                                                        ))
                                                        .color(c),
                                                    );
                                                }
                                                SyncState::Offline => {
                                                    status_dot(ui, palette.text_muted, 2.8);
                                                    ui.label(
                                                        typography::caption(format!(
                                                            "离线 · {}",
                                                            dev.last_seen
                                                        ))
                                                        .color(palette.text_secondary),
                                                    );
                                                }
                                                SyncState::Syncing { done, total } => {
                                                    status_dot(ui, palette.security, 2.8);
                                                    ui.label(
                                                        typography::caption(format!(
                                                            "正在同步 {done}/{total} 条..."
                                                        ))
                                                        .color(palette.security),
                                                    );
                                                }
                                            }
                                        });
                                    });
                                });
                            });
                    }

                    ui.add_space(14.0);

                    // 4. Bottom "配对其他设备" Card
                    Frame::new()
                        .fill(palette.surface)
                        .stroke(palette.stroke_subtle())
                        .corner_radius(radius::lg())
                        .inner_margin(Margin::same(spacing::PANEL_PADDING as i8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                typography::section_title("配对其他设备")
                                    .color(palette.text_primary),
                            );
                            ui.add_space(10.0);

                            let gap = 12.0;
                            let tile_w = ((ui.available_width() - gap) * 0.5).max(110.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = gap;

                                // Left tile: 扫描电脑二维码
                                if mobile_pairing_tile(
                                    ui,
                                    palette,
                                    tile_w,
                                    IconKind::ScanLine,
                                    "扫描电脑二维码",
                                    true,
                                    false,
                                )
                                .clicked()
                                {
                                    match state.mesh.complete_qr_pairing() {
                                        Ok(_) => {
                                            state.show_toast("已模拟扫码并接入新设备");
                                        }
                                        Err(_) => {
                                            state.mesh.refresh_pairing_qr();
                                            let _ = state.mesh.complete_qr_pairing();
                                            state.show_toast("已刷新并模拟扫码接入新设备");
                                        }
                                    }
                                }

                                // Right tile: 显示本机二维码
                                if mobile_pairing_tile(
                                    ui,
                                    palette,
                                    tile_w,
                                    IconKind::QrCode,
                                    "显示本机二维码",
                                    false,
                                    state.pairing_modal_open,
                                )
                                .clicked()
                                {
                                    state.pairing_modal_open = !state.pairing_modal_open;
                                }
                            });

                            // Expandable inline QR preview when toggled
                            if state.pairing_modal_open {
                                ui.add_space(12.0);
                                divider(ui, palette);
                                ui.add_space(12.0);
                                ui.vertical_centered(|ui| {
                                    render_qr_box(
                                        ui,
                                        palette,
                                        &state.mesh.pairing.qr_payload,
                                        156.0,
                                    );
                                    ui.add_space(8.0);
                                    ui.label(
                                        typography::mono_sm(format!(
                                            "{} · 剩余 {}",
                                            state.mesh.pairing.pairing_code,
                                            state.mesh.pairing_countdown_label()
                                        ))
                                        .color(palette.text_secondary),
                                    );
                                    ui.add_space(6.0);
                                    if secondary_button(
                                        ui,
                                        palette,
                                        "刷新二维码",
                                        Some(IconKind::RefreshCw),
                                    )
                                    .clicked()
                                    {
                                        state.mesh.refresh_pairing_qr();
                                        state.show_toast("已刷新本机配对二维码");
                                    }
                                });
                            }

                            ui.add_space(10.0);
                            ui.label(
                                typography::caption(
                                    "配对需验证同一主密码，数据仅在自有设备间点对点加密传输。",
                                )
                                .color(palette.text_secondary),
                            );
                        });
                });
        });
}

fn mobile_pairing_tile(
    ui: &mut Ui,
    palette: &ThemePalette,
    width: f32,
    icon: IconKind,
    label: &str,
    accent: bool,
    selected: bool,
) -> Response {
    let height = 94.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    if ui.is_rect_visible(rect) {
        let base_bg = if palette.is_dark {
            palette.input
        } else {
            palette.canvas
        };
        let bg = if response.hovered() {
            palette.surface_hover
        } else {
            base_bg
        };
        let border = if accent || selected {
            palette.tint(palette.primary, 150)
        } else {
            palette.border_strong
        };
        let painter = ui.painter();
        painter.rect(rect, radius::md(), bg, Stroke::new(1.0, border), StrokeKind::Inside);

        let circle_center = pos2(rect.center().x, rect.top() + 34.0);
        let (circle_bg, icon_fg) = if accent {
            (palette.primary, palette.on_accent)
        } else {
            (palette.surface_active, palette.text_primary)
        };
        painter.circle_filled(circle_center, 20.0, circle_bg);
        paint_icon(
            painter,
            Rect::from_center_size(circle_center, Vec2::splat(20.0)),
            icon,
            icon_fg,
        );

        painter.text(
            pos2(rect.center().x, rect.bottom() - 20.0),
            Align2::CENTER_CENTER,
            label,
            typography::font_label_sm(),
            palette.text_primary,
        );
    }
    response
}
