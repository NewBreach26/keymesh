//! E2E Encrypted Voice Call screens & overlays (D4 desktop, top pill, incoming bar, mobile M4).
//!
//! Strictly follows the KeyMesh Stitch D4 / M4 Dark & Light design system:
//! - Tonal surface hierarchy + crisp 1px borders, zero blur / heavy shadows
//! - Desktop 440px call card, 36px minimized floating pill, 288px incoming call popup
//! - Mobile 390×844 full-screen WebRTC P2P voice call layout

use egui::{
    Align, Align2, Area, Color32, CornerRadius, FontFamily, FontId, Frame, Id, Layout, Margin,
    Order, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};
use keymesh_net::{ActiveCallViewMode, CallPhase, format_call_duration};

use crate::icons::{IconKind, paint_icon};
use crate::state::{AppState, LayoutViewportMode, NavTab};
use crate::theme::{ThemePalette, radius, typography};
use crate::widgets::{divider, secondary_button, security_button};

const ID_AUDIO_DEVICE_POPUP: &str = "keymesh_voice_audio_device_popup";

// ───────────────────────── Desktop Full Call Panel (D4) ─────────────────────────

/// Full-panel E2E Voice Call view (D4) shown when a call is Outgoing or Active (`FullPanel`).
pub fn show_call_panel(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    let snapshot = state.voice.phase.clone();
    let timer_str = state
        .voice
        .timer_label()
        .unwrap_or_else(|| "00:00:00".to_owned());

    let (peer_name, avatar_char, is_active, muted, latency_ms) = match &snapshot {
        CallPhase::Active {
            peer_name,
            avatar_char,
            muted,
            latency_ms,
            ..
        } => (peer_name.clone(), *avatar_char, true, *muted, *latency_ms),
        CallPhase::Outgoing {
            peer_name,
            avatar_char,
            ..
        } => (peer_name.clone(), *avatar_char, false, false, 0),
        CallPhase::Incoming {
            peer_name,
            avatar_char,
            ..
        } => (peer_name.clone(), *avatar_char, false, false, 0),
        CallPhase::Idle => {
            ui.centered_and_justified(|ui| {
                ui.label(typography::body("当前无活跃通话").color(palette.text_muted));
            });
            return;
        }
    };

    let dev_popup_id = Id::new(ID_AUDIO_DEVICE_POPUP);
    let mut show_device_picker = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(dev_popup_id).unwrap_or(false));

    let avail = ui.available_size();
    let card_w = 440.0_f32.min((avail.x - 32.0).max(300.0));

    // Centered workspace canvas with bottom subtle security footer
    egui::TopBottomPanel::bottom("keymesh_voice_d4_footer")
        .exact_height(36.0)
        .frame(
            Frame::new()
                .fill(palette.canvas)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::symmetric(16, 6)),
        )
        .show_inside(ui, |ui| {
            ui.centered_and_justified(|ui| {
                ui.label(
                    typography::caption(
                        "Tox 信令端到端加密 · WebRTC P2P 语音媒体直连（无中心服务器中转）",
                    )
                    .color(palette.text_secondary),
                );
            });
        });

    egui::CentralPanel::default()
        .frame(
            Frame::new()
                .fill(palette.canvas)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::same(16)),
        )
        .show_inside(ui, |ui| {
            let panel_avail = ui.available_size();
            let est_card_h = if show_device_picker { 540.0 } else { 408.0 };
            let pad_x = ((panel_avail.x - card_w) * 0.5).max(0.0);
            let pad_y = ((panel_avail.y - est_card_h) * 0.5).max(12.0);

            egui::ScrollArea::vertical()
                .id_salt("keymesh_voice_d4_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(pad_y);
                    ui.horizontal(|ui| {
                        ui.add_space(pad_x);
                        Frame::new()
                            .fill(palette.surface)
                            .stroke(palette.stroke_subtle())
                            .corner_radius(radius::lg())
                            .inner_margin(Margin::same(20))
                            .show(ui, |ui| {
                                ui.set_width((card_w - 40.0).max(260.0));
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 20.0;

                                    // 1. Top Status Row
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 8.0;
                                        render_webrtc_security_pill(ui, palette);

                                        if is_active {
                                            render_latency_pill(
                                                ui,
                                                palette,
                                                &format!("{latency_ms} ms"),
                                            );
                                        } else {
                                            render_latency_pill(ui, palette, "信令加密中");
                                        }

                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            let min_resp = square_surface_icon_button(
                                                ui,
                                                palette,
                                                IconKind::Minimize2,
                                                32.0,
                                                if is_active {
                                                    "最小化通话窗口"
                                                } else {
                                                    "接通后可最小化"
                                                },
                                            );
                                            if is_active && min_resp.clicked() {
                                                let _ = state.voice.set_view_mode(
                                                    ActiveCallViewMode::MinimizedTopPill,
                                                );
                                            }
                                        });
                                    });

                                    // 2. Center Focal Area
                                    ui.vertical_centered(|ui| {
                                        ui.add_space(6.0);

                                        // 84px circular solid teal avatar + subtle static concentric thin ring
                                        paint_ringed_avatar(
                                            ui,
                                            palette,
                                            avatar_char,
                                            84.0,
                                            palette.avatar_emerald,
                                            palette.security,
                                        );

                                        ui.add_space(12.0);
                                        ui.label(
                                            typography::display_lg(&peer_name)
                                                .color(palette.text_primary),
                                        );
                                        ui.add_space(4.0);

                                        let (status_text, status_col) = if is_active {
                                            if muted {
                                                ("已静音 · 加密语音通话中", palette.warning)
                                            } else {
                                                (
                                                    "加密语音通话中",
                                                    if palette.is_dark {
                                                        palette.security
                                                    } else {
                                                        palette.text_secondary
                                                    },
                                                )
                                            }
                                        } else {
                                            ("正在通过 Tox 加密呼叫…", palette.primary)
                                        };
                                        ui.label(typography::body(status_text).color(status_col));

                                        ui.add_space(10.0);

                                        if is_active {
                                            // Crisp monospace timer + minimal 5-bar signal level indicator
                                            ui.horizontal(|ui| {
                                                let group_w = 132.0;
                                                let pad =
                                                    ((ui.available_width() - group_w) * 0.5).max(0.0);
                                                ui.add_space(pad);
                                                ui.spacing_mut().item_spacing.x = 12.0;

                                                ui.label(
                                                    egui::RichText::new(&timer_str)
                                                        .font(FontId::new(
                                                            18.0,
                                                            FontFamily::Monospace,
                                                        ))
                                                        .strong()
                                                        .color(palette.text_primary),
                                                );
                                                paint_signal_bars(ui, palette, !muted);
                                            });
                                        } else {
                                            // Outgoing state: allow testing live transition to active call
                                            ui.add_space(4.0);
                                            if security_button(
                                                ui,
                                                palette,
                                                "模拟对方接听",
                                                Some(IconKind::Phone),
                                            )
                                            .clicked()
                                            {
                                                let _ = state.voice.accept();
                                                state.show_toast(format!(
                                                    "已与 {} 建立 WebRTC P2P 通话",
                                                    peer_name
                                                ));
                                            }
                                        }

                                        ui.add_space(6.0);
                                    });

                                    // 3. Optional inline Audio Device Selector
                                    if show_device_picker {
                                        render_audio_device_selector(ui, state, palette);
                                    }

                                    // 4. Bottom 4 Circular Controls
                                    divider(ui, palette);

                                    let active_mic_label = short_device_name(
                                        state
                                            .voice
                                            .audio_devices
                                            .microphones
                                            .get(state.voice.audio_devices.selected_mic)
                                            .map(String::as_str)
                                            .unwrap_or("音频设备"),
                                    );

                                    let col_w = (ui.available_width() / 4.0).max(60.0);
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 0.0;

                                        // 1) 静音
                                        ui.allocate_ui_with_layout(
                                            vec2(col_w, 72.0),
                                            Layout::top_down(Align::Center),
                                            |ui| {
                                                let fill = if muted {
                                                    Some(palette.warning)
                                                } else {
                                                    None
                                                };
                                                let fg = if muted {
                                                    Some(palette.on_warning)
                                                } else {
                                                    None
                                                };
                                                let btn = circular_call_button(
                                                    ui,
                                                    palette,
                                                    if muted {
                                                        IconKind::MicOff
                                                    } else {
                                                        IconKind::Mic
                                                    },
                                                    48.0,
                                                    fill,
                                                    fg,
                                                    false,
                                                );
                                                if is_active && btn.clicked() {
                                                    let _ = state.voice.toggle_mute();
                                                }
                                                ui.add_space(6.0);
                                                ui.label(
                                                    typography::label_sm(if muted {
                                                        "已静音"
                                                    } else {
                                                        "静音"
                                                    })
                                                    .color(if muted {
                                                        palette.warning
                                                    } else {
                                                        palette.text_secondary
                                                    }),
                                                );
                                            },
                                        );

                                        // 2) 音频设备
                                        ui.allocate_ui_with_layout(
                                            vec2(col_w, 72.0),
                                            Layout::top_down(Align::Center),
                                            |ui| {
                                                let btn = circular_call_button(
                                                    ui,
                                                    palette,
                                                    IconKind::Volume2,
                                                    48.0,
                                                    None,
                                                    None,
                                                    show_device_picker,
                                                );
                                                if btn
                                                    .on_hover_text("选择麦克风与扬声器")
                                                    .clicked()
                                                {
                                                    show_device_picker = !show_device_picker;
                                                }
                                                ui.add_space(6.0);
                                                ui.label(
                                                    typography::label_sm(&active_mic_label).color(
                                                        if show_device_picker {
                                                            palette.primary
                                                        } else {
                                                            palette.text_secondary
                                                        },
                                                    ),
                                                );
                                            },
                                        );

                                        // 3) 最小化
                                        ui.allocate_ui_with_layout(
                                            vec2(col_w, 72.0),
                                            Layout::top_down(Align::Center),
                                            |ui| {
                                                let btn = circular_call_button(
                                                    ui,
                                                    palette,
                                                    IconKind::Minimize2,
                                                    48.0,
                                                    None,
                                                    None,
                                                    false,
                                                );
                                                if is_active && btn.clicked() {
                                                    let _ = state.voice.set_view_mode(
                                                        ActiveCallViewMode::MinimizedTopPill,
                                                    );
                                                }
                                                ui.add_space(6.0);
                                                ui.label(
                                                    typography::label_sm("最小化")
                                                        .color(palette.text_secondary),
                                                );
                                            },
                                        );

                                        // 4) 挂断
                                        ui.allocate_ui_with_layout(
                                            vec2(col_w, 72.0),
                                            Layout::top_down(Align::Center),
                                            |ui| {
                                                let btn = circular_call_button(
                                                    ui,
                                                    palette,
                                                    IconKind::PhoneOff,
                                                    48.0,
                                                    Some(palette.danger),
                                                    Some(palette.on_accent),
                                                    false,
                                                );
                                                if btn.clicked() {
                                                    hang_up_and_log(state);
                                                    show_device_picker = false;
                                                }
                                                ui.add_space(6.0);
                                                ui.label(
                                                    typography::label_sm("挂断").color(
                                                        if palette.is_dark {
                                                            palette.danger
                                                        } else {
                                                            palette.text_primary
                                                        },
                                                    ),
                                                );
                                            },
                                        );
                                    });
                                });
                            });
                    });
                });
        });

    ui.ctx()
        .data_mut(|d| d.insert_temp(dev_popup_id, show_device_picker));
}

fn render_audio_device_selector(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    Frame::new()
        .fill(if palette.is_dark {
            palette.input
        } else {
            palette.canvas
        })
        .stroke(palette.stroke_subtle())
        .corner_radius(radius::md())
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;

            ui.label(typography::label_sm("输入设备（麦克风）").color(palette.text_secondary));
            let mics = state.voice.audio_devices.microphones.clone();
            let sel_mic = state.voice.audio_devices.selected_mic;
            for (idx, mic) in mics.iter().enumerate() {
                if device_option_row(ui, palette, mic, idx == sel_mic).clicked() {
                    let _ = state.voice.select_microphone(idx);
                    state.show_toast(format!("已切换麦克风：{}", mic));
                }
            }

            ui.add_space(2.0);
            ui.label(typography::label_sm("输出设备（扬声器）").color(palette.text_secondary));
            let spks = state.voice.audio_devices.speakers.clone();
            let sel_spk = state.voice.audio_devices.selected_speaker;
            for (idx, spk) in spks.iter().enumerate() {
                if device_option_row(ui, palette, spk, idx == sel_spk).clicked() {
                    let _ = state.voice.select_speaker(idx);
                    state.show_toast(format!("已切换扬声器：{}", spk));
                }
            }
        });
}

fn device_option_row(
    ui: &mut Ui,
    palette: &ThemePalette,
    name: &str,
    selected: bool,
) -> Response {
    let w = ui.available_width().max(120.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 26.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let bg = if selected {
            palette.surface_active
        } else if resp.hovered() {
            palette.surface_hover
        } else {
            Color32::TRANSPARENT
        };
        if bg != Color32::TRANSPARENT {
            ui.painter().rect_filled(rect, radius::xs(), bg);
        }
        let dot_col = if selected {
            palette.security
        } else {
            palette.border_strong
        };
        ui.painter()
            .circle_filled(pos2(rect.left() + 10.0, rect.center().y), 3.0, dot_col);
        ui.painter().text(
            pos2(rect.left() + 20.0, rect.center().y),
            Align2::LEFT_CENTER,
            name,
            typography::font_caption(),
            if selected {
                palette.text_primary
            } else {
                palette.text_secondary
            },
        );
    }
    resp
}

// ───────────────────────── Minimized Top Pill ─────────────────────────

/// Minimized floating top pill shown across screens when call is in `MinimizedTopPill` mode.
pub fn show_top_minimized_pill(ctx: &egui::Context, state: &mut AppState, palette: &ThemePalette) {
    let CallPhase::Active {
        peer_name,
        elapsed_secs,
        muted,
        view_mode: ActiveCallViewMode::MinimizedTopPill,
        ..
    } = &state.voice.phase
    else {
        return;
    };

    let peer_name = peer_name.clone();
    let duration = format_call_duration(*elapsed_secs);
    let is_muted = *muted;

    Area::new(Id::new("voice_top_minimized_pill"))
        .order(Order::Foreground)
        .anchor(Align2::CENTER_TOP, vec2(0.0, 10.0))
        .show(ctx, |ui| {
            Frame::new()
                .fill(palette.surface)
                .stroke(palette.stroke_strong())
                .corner_radius(radius::pill())
                .inner_margin(Margin::symmetric(12, 6))
                .show(ui, |ui| {
                    ui.set_height(24.0);
                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;

                        // Live dot
                        let (dot_r, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                        ui.painter().circle_filled(
                            dot_r.center(),
                            3.5,
                            if is_muted {
                                palette.warning
                            } else {
                                palette.security
                            },
                        );

                        ui.label(
                            typography::label_sm(format!("与 {} 通话中", peer_name))
                                .color(palette.text_primary),
                        );
                        ui.label(typography::mono_sm(&duration).color(palette.text_secondary));

                        // 1px vertical separator
                        let (sep_r, _) = ui.allocate_exact_size(vec2(1.0, 14.0), Sense::hover());
                        ui.painter().line_segment(
                            [
                                pos2(sep_r.center().x, sep_r.top()),
                                pos2(sep_r.center().x, sep_r.bottom()),
                            ],
                            palette.stroke_subtle(),
                        );

                        // [静音]
                        if pill_mini_button(
                            ui,
                            palette,
                            if is_muted { "取消静音" } else { "静音" },
                            if is_muted {
                                palette.warning
                            } else if palette.is_dark {
                                palette.surface_hover
                            } else {
                                palette.canvas
                            },
                            if is_muted {
                                palette.on_warning
                            } else {
                                palette.text_primary
                            },
                            if is_muted {
                                None
                            } else {
                                Some(palette.border_subtle)
                            },
                        )
                        .clicked()
                        {
                            let _ = state.voice.toggle_mute();
                        }

                        // [展开]
                        if pill_mini_button(
                            ui,
                            palette,
                            "展开",
                            if palette.is_dark {
                                palette.surface_hover
                            } else {
                                palette.canvas
                            },
                            palette.text_primary,
                            Some(palette.border_subtle),
                        )
                        .clicked()
                        {
                            let _ = state.voice.set_view_mode(ActiveCallViewMode::FullPanel);
                        }

                        // [挂断]
                        if pill_mini_button(
                            ui,
                            palette,
                            "挂断",
                            palette.danger,
                            palette.on_accent,
                            None,
                        )
                        .clicked()
                        {
                            hang_up_and_log(state);
                        }
                    });
                });
        });
}

// ───────────────────────── Incoming Call Top-Right Popup ─────────────────────────

/// Top-right 288px incoming call notification overlay when `voice.phase` is `CallPhase::Incoming`.
pub fn show_incoming_overlay(ctx: &egui::Context, state: &mut AppState, palette: &ThemePalette) {
    // TrayStandbyPreview renders its own incoming bar; Mobile renders full-screen mobile call.
    if state.settings.layout_mode != LayoutViewportMode::Desktop
        || ctx.content_rect().width() < 680.0
    {
        return;
    }

    let CallPhase::Incoming {
        peer_id,
        peer_name,
        avatar_char,
        ..
    } = &state.voice.phase
    else {
        return;
    };

    let peer_id = peer_id.clone();
    let peer_name = peer_name.clone();
    let avatar_char = *avatar_char;

    Area::new(Id::new("voice_incoming_overlay"))
        .order(Order::Foreground)
        .anchor(Align2::RIGHT_TOP, vec2(-16.0, 16.0))
        .show(ctx, |ui| {
            Frame::new()
                .fill(palette.surface)
                .stroke(palette.stroke_strong())
                .corner_radius(radius::lg())
                .inner_margin(Margin::ZERO)
                .show(ui, |ui| {
                    ui.set_width(288.0);
                    ui.spacing_mut().item_spacing = Vec2::ZERO;

                    // 1. Header bar ("Tox 加密语音来电" + close X)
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
                            ui.set_width(264.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let (ic_r, _) =
                                    ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                                paint_icon(
                                    ui.painter(),
                                    ic_r,
                                    IconKind::PhoneIncoming,
                                    palette.security,
                                );
                                ui.label(
                                    typography::label_sm("Tox 加密语音来电").color(
                                        if palette.is_dark {
                                            palette.security
                                        } else {
                                            palette.text_primary
                                        },
                                    ),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let (xr, xresp) =
                                        ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                                    if ui.is_rect_visible(xr) {
                                        if xresp.hovered() {
                                            ui.painter().rect_filled(
                                                xr,
                                                radius::xs(),
                                                palette.surface_hover,
                                            );
                                        }
                                        paint_icon(
                                            ui.painter(),
                                            Rect::from_center_size(xr.center(), Vec2::splat(12.0)),
                                            IconKind::X,
                                            if xresp.hovered() {
                                                palette.text_primary
                                            } else {
                                                palette.text_secondary
                                            },
                                        );
                                    }
                                    if xresp.on_hover_text("忽略来电").clicked() {
                                        let _ = state.voice.reject();
                                    }
                                });
                            });
                        });
                    divider(ui, palette);

                    // 2. Center caller info (56px avatar with ring + name + subtitle)
                    Frame::new()
                        .fill(palette.surface)
                        .inner_margin(Margin {
                            left: 16,
                            right: 16,
                            top: 16,
                            bottom: 12,
                        })
                        .show(ui, |ui| {
                            ui.set_width(256.0);
                            ui.vertical_centered(|ui| {
                                paint_ringed_avatar(
                                    ui,
                                    palette,
                                    avatar_char,
                                    56.0,
                                    palette.primary,
                                    palette.primary,
                                );
                                ui.add_space(10.0);
                                ui.label(
                                    typography::section_title(&peer_name)
                                        .color(palette.text_primary),
                                );
                                ui.add_space(2.0);
                                ui.label(
                                    typography::caption("邀请你进行加密语音通话 · WebRTC")
                                        .color(palette.text_secondary),
                                );
                            });
                        });

                    // 3. Bottom 3 circular actions (拒接 | 发消息 | 接听)
                    Frame::new()
                        .fill(palette.surface)
                        .corner_radius(CornerRadius {
                            nw: 0,
                            ne: 0,
                            sw: 12,
                            se: 12,
                        })
                        .inner_margin(Margin {
                            left: 16,
                            right: 16,
                            top: 4,
                            bottom: 16,
                        })
                        .show(ui, |ui| {
                            ui.set_width(256.0);
                            let col_w = 256.0 / 3.0;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;

                                // 拒接 (red 44px)
                                ui.allocate_ui_with_layout(
                                    vec2(col_w, 66.0),
                                    Layout::top_down(Align::Center),
                                    |ui| {
                                        if circular_call_button(
                                            ui,
                                            palette,
                                            IconKind::PhoneOff,
                                            44.0,
                                            Some(palette.danger),
                                            Some(palette.on_accent),
                                            false,
                                        )
                                        .clicked()
                                        {
                                            let _ = state.voice.reject();
                                            state.show_toast("已拒接语音来电");
                                        }
                                        ui.add_space(4.0);
                                        ui.label(
                                            typography::label_sm("拒接")
                                                .color(palette.text_secondary),
                                        );
                                    },
                                );

                                // 发消息 (neutral 36px, vertically aligned)
                                ui.allocate_ui_with_layout(
                                    vec2(col_w, 66.0),
                                    Layout::top_down(Align::Center),
                                    |ui| {
                                        ui.add_space(4.0);
                                        if circular_call_button(
                                            ui,
                                            palette,
                                            IconKind::MessageSquareLock,
                                            36.0,
                                            None,
                                            None,
                                            false,
                                        )
                                        .clicked()
                                        {
                                            let _ = state.voice.reject();
                                            state.active_tab = NavTab::Messenger;
                                            let _ = state.messenger.select_friend(&peer_id);
                                            state.mobile_chat_open = true;
                                            state.show_toast(format!("已切换至与 {} 的文字会话", peer_name));
                                        }
                                        ui.add_space(8.0);
                                        ui.label(
                                            typography::caption("发消息")
                                                .color(palette.text_secondary),
                                        );
                                    },
                                );

                                // 接听 (green 44px)
                                ui.allocate_ui_with_layout(
                                    vec2(col_w, 66.0),
                                    Layout::top_down(Align::Center),
                                    |ui| {
                                        if circular_call_button(
                                            ui,
                                            palette,
                                            IconKind::Phone,
                                            44.0,
                                            Some(palette.security),
                                            Some(palette.on_accent),
                                            false,
                                        )
                                        .clicked()
                                        {
                                            let _ = state.voice.accept();
                                        }
                                        ui.add_space(4.0);
                                        ui.label(
                                            typography::label_sm("接听").color(if palette.is_dark {
                                                palette.security
                                            } else {
                                                palette.text_primary
                                            }),
                                        );
                                    },
                                );
                            });
                        });
                });
        });
}

// ───────────────────────── Mobile Full-Screen Voice Call (M4) ─────────────────────────

/// Full-screen mobile WebRTC voice call view (`390×844`, M4).
pub fn show_mobile_call(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    let snapshot = state.voice.phase.clone();
    let timer_str = state
        .voice
        .timer_label()
        .unwrap_or_else(|| "00:00:00".to_owned());

    let (peer_id, peer_name, avatar_char, is_active, is_incoming, muted, speaker_on, latency_ms) =
        match &snapshot {
            CallPhase::Active {
                peer_id,
                peer_name,
                avatar_char,
                muted,
                speaker_on,
                latency_ms,
                ..
            } => (
                peer_id.clone(),
                peer_name.clone(),
                *avatar_char,
                true,
                false,
                *muted,
                *speaker_on,
                *latency_ms,
            ),
            CallPhase::Outgoing {
                peer_id,
                peer_name,
                avatar_char,
            } => (
                peer_id.clone(),
                peer_name.clone(),
                *avatar_char,
                false,
                false,
                false,
                true,
                24,
            ),
            CallPhase::Incoming {
                peer_id,
                peer_name,
                avatar_char,
                ..
            } => (
                peer_id.clone(),
                peer_name.clone(),
                *avatar_char,
                false,
                true,
                false,
                true,
                24,
            ),
            CallPhase::Idle => return,
        };

    Frame::new()
        .fill(palette.canvas)
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            let full_h = ui.available_height().max(520.0);
            let full_w = ui.available_width().max(260.0);
            ui.set_min_size(vec2(full_w, full_h));

            // 1. Top bar: minimize chevron + green E2E pill + right spacer
            ui.horizontal(|ui| {
                let min_btn = circular_call_button(
                    ui,
                    palette,
                    IconKind::ChevronDown,
                    36.0,
                    None,
                    None,
                    false,
                );
                if min_btn.on_hover_text("最小化通话").clicked() && is_active {
                    let _ = state
                        .voice
                        .set_view_mode(ActiveCallViewMode::MinimizedTopPill);
                }

                // Center pill
                let pill_area_w = (full_w - 72.0).max(160.0);
                ui.allocate_ui_with_layout(
                    vec2(pill_area_w, 36.0),
                    Layout::centered_and_justified(egui::Direction::LeftToRight),
                    |ui| {
                        render_webrtc_security_pill(ui, palette);
                    },
                );

                // Symmetric right spacer
                ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
            });

            // 2. Upper-middle focal area
            let top_space = ((full_h - 460.0) * 0.42).clamp(24.0, 96.0);
            ui.add_space(top_space);

            ui.vertical_centered(|ui| {
                // 104px circular avatar with thin concentric ring
                let av_fill = if is_incoming {
                    palette.primary
                } else {
                    palette.avatar_emerald
                };
                let ring_col = if is_incoming {
                    palette.primary
                } else {
                    palette.security
                };
                paint_ringed_avatar(ui, palette, avatar_char, 104.0, av_fill, ring_col);

                ui.add_space(18.0);
                ui.label(typography::display_lg(&peer_name).color(palette.text_primary));
                ui.add_space(10.0);

                if is_active {
                    // Monospace timer + 5-bar audio indicator
                    ui.horizontal(|ui| {
                        let group_w = 132.0;
                        let pad = ((ui.available_width() - group_w) * 0.5).max(0.0);
                        ui.add_space(pad);
                        ui.spacing_mut().item_spacing.x = 12.0;
                        ui.label(
                            egui::RichText::new(&timer_str)
                                .font(FontId::new(18.0, FontFamily::Monospace))
                                .strong()
                                .color(palette.text_primary),
                        );
                        paint_signal_bars(ui, palette, !muted);
                    });
                    ui.add_space(8.0);
                    ui.label(
                        typography::caption(format!("Tox 信令已加密 · 延迟 {}ms", latency_ms))
                            .color(palette.text_secondary),
                    );
                } else if is_incoming {
                    ui.label(
                        typography::body("邀请你进行加密语音通话 · WebRTC")
                            .color(palette.text_secondary),
                    );
                } else {
                    ui.label(
                        typography::body("正在通过 Tox 加密呼叫…").color(palette.primary),
                    );
                    ui.add_space(10.0);
                    if security_button(ui, palette, "模拟对方接听", Some(IconKind::Phone)).clicked()
                    {
                        let _ = state.voice.accept();
                    }
                }
            });

            // 3. Lower control grid pinned near bottom
            ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                ui.add_space(20.0);

                if is_incoming {
                    // Incoming mobile controls: Decline & Accept + Switch to text
                    if secondary_button(ui, palette, "转文字消息回复", Some(IconKind::MessageSquareLock))
                        .clicked()
                    {
                        let _ = state.voice.reject();
                        state.active_tab = NavTab::Messenger;
                        let _ = state.messenger.select_friend(&peer_id);
                        state.mobile_chat_open = true;
                    }
                    ui.add_space(18.0);

                    let half_w = (full_w * 0.5).max(120.0);
                    ui.allocate_ui_with_layout(
                        vec2(full_w, 90.0),
                        Layout::left_to_right(Align::TOP),
                        |ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.allocate_ui_with_layout(
                            vec2(half_w, 86.0),
                            Layout::top_down(Align::Center),
                            |ui| {
                                if circular_call_button(
                                    ui,
                                    palette,
                                    IconKind::PhoneOff,
                                    64.0,
                                    Some(palette.danger),
                                    Some(palette.on_accent),
                                    false,
                                )
                                .clicked()
                                {
                                    let _ = state.voice.reject();
                                }
                                ui.add_space(6.0);
                                ui.label(typography::label_sm("拒接").color(palette.text_secondary));
                            },
                        );
                        ui.allocate_ui_with_layout(
                            vec2(half_w, 86.0),
                            Layout::top_down(Align::Center),
                            |ui| {
                                if circular_call_button(
                                    ui,
                                    palette,
                                    IconKind::Phone,
                                    64.0,
                                    Some(palette.security),
                                    Some(palette.on_accent),
                                    false,
                                )
                                .clicked()
                                {
                                    let _ = state.voice.accept();
                                }
                                ui.add_space(6.0);
                                ui.label(typography::label_sm("接听").color(palette.security));
                            },
                        );
                        },
                    );
                } else {
                    // Centered 68px red hang-up button
                    if circular_call_button(
                        ui,
                        palette,
                        IconKind::PhoneOff,
                        68.0,
                        Some(palette.danger),
                        Some(palette.on_accent),
                        false,
                    )
                    .on_hover_text("挂断通话")
                    .clicked()
                    {
                        hang_up_and_log(state);
                    }

                    ui.add_space(24.0);

                    // 3 circular 60px buttons: 静音 | 扬声器 | 切回聊天
                    let col_w = ((full_w - 16.0) / 3.0).max(80.0);
                    ui.allocate_ui_with_layout(
                        vec2(full_w, 88.0),
                        Layout::left_to_right(Align::TOP),
                        |ui| {
                        ui.add_space(8.0);
                        ui.spacing_mut().item_spacing.x = 0.0;

                        // 1. 静音
                        ui.allocate_ui_with_layout(
                            vec2(col_w, 84.0),
                            Layout::top_down(Align::Center),
                            |ui| {
                                let fill = if muted { Some(palette.warning) } else { None };
                                let fg = if muted { Some(palette.on_warning) } else { None };
                                if circular_call_button(
                                    ui,
                                    palette,
                                    if muted { IconKind::MicOff } else { IconKind::Mic },
                                    60.0,
                                    fill,
                                    fg,
                                    false,
                                )
                                .clicked()
                                    && is_active
                                {
                                    let _ = state.voice.toggle_mute();
                                }
                                ui.add_space(6.0);
                                ui.label(
                                    typography::label_sm(if muted { "已静音" } else { "静音" })
                                        .color(if muted {
                                            palette.warning
                                        } else {
                                            palette.text_secondary
                                        }),
                                );
                            },
                        );

                        // 2. 扬声器
                        ui.allocate_ui_with_layout(
                            vec2(col_w, 84.0),
                            Layout::top_down(Align::Center),
                            |ui| {
                                if circular_call_button(
                                    ui,
                                    palette,
                                    if speaker_on {
                                        IconKind::Volume2
                                    } else {
                                        IconKind::VolumeX
                                    },
                                    60.0,
                                    None,
                                    None,
                                    speaker_on && is_active,
                                )
                                .clicked()
                                    && is_active
                                {
                                    let _ = state.voice.toggle_speaker();
                                }
                                ui.add_space(6.0);
                                ui.label(
                                    typography::label_sm(if speaker_on { "扬声器" } else { "听筒" })
                                        .color(palette.text_secondary),
                                );
                            },
                        );

                        // 3. 切回聊天
                        ui.allocate_ui_with_layout(
                            vec2(col_w, 84.0),
                            Layout::top_down(Align::Center),
                            |ui| {
                                if circular_call_button(
                                    ui,
                                    palette,
                                    IconKind::MessageSquareLock,
                                    60.0,
                                    None,
                                    None,
                                    false,
                                )
                                .clicked()
                                {
                                    if is_active {
                                        let _ = state
                                            .voice
                                            .set_view_mode(ActiveCallViewMode::MinimizedTopPill);
                                    }
                                    state.active_tab = NavTab::Messenger;
                                    let _ = state.messenger.select_friend(&peer_id);
                                    state.mobile_chat_open = true;
                                }
                                ui.add_space(6.0);
                                ui.label(
                                    typography::label_sm("切回聊天").color(palette.text_secondary),
                                );
                            },
                        );
                        },
                    );
                }
            });
        });
}

// ───────────────────────── Shared Helpers & Painters ─────────────────────────

fn hang_up_and_log(state: &mut AppState) {
    let peer_id = state.voice.active_peer_id().map(str::to_owned);
    if let Some(summary) = state.voice.hang_up() {
        if let Some(pid) = peer_id {
            let _ = state.messenger.append_call_log(&pid, &summary);
        }
        state.show_toast(format!("通话结束 · {}", summary));
    } else {
        state.show_toast("已取消语音呼叫");
    }
}

fn render_webrtc_security_pill(ui: &mut Ui, palette: &ThemePalette) {
    let fg = if palette.is_dark {
        palette.security
    } else {
        palette.text_primary
    };
    let galley = ui.painter().layout_no_wrap(
        "E2E · WebRTC P2P 直连".to_owned(),
        typography::font_label_sm(),
        fg,
    );
    let desired = vec2(galley.size().x + 34.0, 26.0);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    if ui.is_rect_visible(rect) {
        let bg = if palette.is_dark {
            palette.input
        } else {
            palette.canvas
        };
        let border = if palette.is_dark {
            palette.tint(palette.security, 110)
        } else {
            palette.border_strong
        };
        ui.painter()
            .rect(rect, radius::pill(), bg, Stroke::new(1.0, border), StrokeKind::Inside);
        let ic_rect =
            Rect::from_center_size(pos2(rect.left() + 15.0, rect.center().y), Vec2::splat(13.0));
        paint_icon(ui.painter(), ic_rect, IconKind::ShieldCheck, palette.security);
        ui.painter().galley(
            pos2(rect.left() + 26.0, rect.center().y - galley.size().y * 0.5),
            galley,
            fg,
        );
    }
}

fn render_latency_pill(ui: &mut Ui, palette: &ThemePalette, text: &str) {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), typography::font_mono_sm(), palette.text_secondary);
    let desired = vec2(galley.size().x + 18.0, 26.0);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    if ui.is_rect_visible(rect) {
        let bg = if palette.is_dark {
            palette.input
        } else {
            palette.canvas
        };
        ui.painter()
            .rect(rect, radius::pill(), bg, palette.stroke_subtle(), StrokeKind::Inside);
        ui.painter().galley(
            pos2(
                rect.center().x - galley.size().x * 0.5,
                rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            palette.text_secondary,
        );
    }
}

fn paint_ringed_avatar(
    ui: &mut Ui,
    palette: &ThemePalette,
    ch: char,
    diameter: f32,
    fill: Color32,
    ring_color: Color32,
) {
    let ring_pad = (diameter * 0.1).clamp(6.0, 10.0);
    let outer = diameter + ring_pad * 2.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(outer), Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let center = rect.center();
        painter.circle_stroke(
            center,
            outer * 0.5 - 0.5,
            Stroke::new(1.0, palette.tint(ring_color, 95)),
        );
        painter.circle_filled(center, diameter * 0.5, fill);

        let mut buf = [0u8; 4];
        let glyph = ch.encode_utf8(&mut buf);
        let font = FontId::new((diameter * 0.34).clamp(18.0, 34.0), FontFamily::Proportional);
        painter.text(center, Align2::CENTER_CENTER, glyph, font, palette.on_accent);
    }
}

/// Minimal 5-bar static audio level indicator (no jittery animations).
fn paint_signal_bars(ui: &mut Ui, palette: &ThemePalette, active: bool) {
    let (rect, _) = ui.allocate_exact_size(vec2(36.0, 18.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        let heights = [8.0_f32, 14.0, 16.0, 10.0, 6.0];
        let bar_w = 4.0;
        let gap = 4.0;
        let bottom = rect.bottom() - 1.0;
        for (i, &h) in heights.iter().enumerate() {
            let x = rect.left() + (i as f32) * (bar_w + gap);
            let bar = Rect::from_min_max(pos2(x, bottom - h), pos2(x + bar_w, bottom));
            let col = if active && i < 4 {
                palette.security
            } else {
                palette.border_strong
            };
            ui.painter().rect_filled(bar, CornerRadius::same(2), col);
        }
    }
}

fn circular_call_button(
    ui: &mut Ui,
    palette: &ThemePalette,
    icon: IconKind,
    size: f32,
    fill_override: Option<Color32>,
    fg_override: Option<Color32>,
    highlighted: bool,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if ui.is_rect_visible(rect) {
        let (bg, border, fg) = match fill_override {
            Some(fill) => {
                let b = if resp.is_pointer_button_down_on() {
                    fill.linear_multiply(0.84)
                } else if resp.hovered() {
                    fill.linear_multiply(0.92)
                } else {
                    fill
                };
                (b, Stroke::NONE, fg_override.unwrap_or(palette.on_accent))
            }
            None => {
                let base_bg = if palette.is_dark {
                    palette.input
                } else {
                    palette.canvas
                };
                let bg = if resp.is_pointer_button_down_on() {
                    palette.surface_active
                } else if resp.hovered() {
                    palette.surface_hover
                } else if highlighted {
                    palette.surface_active
                } else {
                    base_bg
                };
                let border = if highlighted {
                    Stroke::new(1.0, palette.primary)
                } else {
                    palette.stroke_strong()
                };
                let fg = if highlighted {
                    palette.primary
                } else {
                    palette.text_primary
                };
                (bg, border, fg)
            }
        };
        ui.painter()
            .rect(rect, radius::pill(), bg, border, StrokeKind::Inside);
        let icon_side = (size * 0.40).clamp(15.0, 24.0);
        paint_icon(
            ui.painter(),
            Rect::from_center_size(rect.center(), Vec2::splat(icon_side)),
            icon,
            fg,
        );
    }
    resp
}

fn square_surface_icon_button(
    ui: &mut Ui,
    palette: &ThemePalette,
    icon: IconKind,
    size: f32,
    tooltip: &str,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if ui.is_rect_visible(rect) {
        let bg = if resp.hovered() {
            palette.surface_hover
        } else if palette.is_dark {
            palette.input
        } else {
            palette.canvas
        };
        let fg = if resp.hovered() {
            palette.text_primary
        } else {
            palette.text_secondary
        };
        ui.painter()
            .rect(rect, radius::sm(), bg, palette.stroke_subtle(), StrokeKind::Inside);
        paint_icon(
            ui.painter(),
            Rect::from_center_size(rect.center(), Vec2::splat(15.0)),
            icon,
            fg,
        );
    }
    resp.on_hover_text(tooltip)
}

fn pill_mini_button(
    ui: &mut Ui,
    palette: &ThemePalette,
    label: &str,
    bg: Color32,
    fg: Color32,
    border: Option<Color32>,
) -> Response {
    let g = ui
        .painter()
        .layout_no_wrap(label.to_owned(), typography::font_label_sm(), fg);
    let desired = vec2((g.size().x + 14.0).max(38.0), 22.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if resp.hovered() {
            if border.is_some() {
                palette.surface_active
            } else {
                bg.linear_multiply(0.9)
            }
        } else {
            bg
        };
        let stroke = match border {
            Some(c) => Stroke::new(1.0, c),
            None => Stroke::NONE,
        };
        ui.painter()
            .rect(rect, radius::xs(), fill, stroke, StrokeKind::Inside);
        ui.painter().galley(
            pos2(
                rect.center().x - g.size().x * 0.5,
                rect.center().y - g.size().y * 0.5,
            ),
            g,
            fg,
        );
    }
    resp
}

fn short_device_name(full: &str) -> String {
    full.split('(')
        .next()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("音频设备")
        .to_owned()
}
