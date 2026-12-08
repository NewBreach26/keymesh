//! P2P Encrypted Messenger screens (D3 desktop 2-pane & M3/M4 mobile).
//!
//! Strictly follows the KeyMesh Stitch D3 / M3 Dark & Light design system:
//! - Tonal surface hierarchy + crisp 1px borders, zero blur / heavy shadows
//! - Full support for Text, P2P FileTransfer, SharedCredential, and CallLog messages
//! - Interactive Tox ID QR modal, Add Friend modal, Friend Requests modal, and Vault Picker modal

use egui::{
    Align, Align2, CentralPanel, Color32, CornerRadius, Frame, Id, Key, Layout, Margin, Modifiers,
    Order, Rect, Response, RichText, ScrollArea, Sense, SidePanel, Stroke, StrokeKind, TextEdit,
    TopBottomPanel, Ui, Vec2, pos2, vec2,
};
use keymesh_core::{QrMatrix, VaultRecord};
use keymesh_net::{
    ChatMessage, DeliveryState, FileTransferPayload, Friend, MessageKind, OnlineStatus,
    SharedCredentialPayload, ToxIdentity, TransferStatus,
};

use crate::icons::{IconKind, icon_button_sized, paint_icon};
use crate::state::AppState;
use crate::theme::{AvatarTone, ThemePalette, avatar_tone_for_key, radius, typography};
use crate::widgets::{
    danger_button, divider, initial_avatar, paint_left_accent, paint_qr_matrix, primary_button,
    progress_bar_thin, search_input, secondary_button, security_button,
};

// ───────────────────────── Ephemeral UI State Keys ─────────────────────────

const ID_FRIEND_SEARCH: &str = "keymesh_messenger_friend_search";
const ID_COMPOSER_FOCUSED: &str = "keymesh_messenger_composer_focused";
const ID_RIGHT_DRAWER: &str = "keymesh_messenger_right_drawer";
const ID_MOBILE_ATTACH_OPEN: &str = "keymesh_messenger_mobile_attach_open";
const ID_ADD_FRIEND_ERROR: &str = "keymesh_messenger_add_friend_err";
const ID_VAULT_PICKER_QUERY: &str = "keymesh_messenger_vault_picker_query";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum RightDrawerMode {
    #[default]
    None,
    Files,
    Details,
}

// ───────────────────────── Public Entrypoints ─────────────────────────

/// Desktop 2-pane P2P Messenger screen (D3).
pub fn show_desktop(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    // 1. Left Friends & Status Sidebar (280px wide)
    SidePanel::left("keymesh_messenger_friends_sidebar")
        .exact_width(280.0)
        .resizable(false)
        .frame(
            Frame::new()
                .fill(palette.sidebar)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::ZERO),
        )
        .show_inside(ui, |ui| {
            let panel_rect = ui.max_rect();
            ui.painter().line_segment(
                [
                    pos2(panel_rect.right() - 0.5, panel_rect.top()),
                    pos2(panel_rect.right() - 0.5, panel_rect.bottom()),
                ],
                palette.stroke_subtle(),
            );
            render_desktop_sidebar(ui, state, palette);
        });

    // 2. Right Main Chat Area (flex-1)
    CentralPanel::default()
        .frame(
            Frame::new()
                .fill(palette.canvas)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::ZERO),
        )
        .show_inside(ui, |ui| {
            render_desktop_chat_area(ui, state, palette);
        });

    // 3. Modals
    render_messenger_modals(ui.ctx(), state, palette, false);
}

/// Mobile P2P Messenger screen (M3 friend list + M4 chat detail).
pub fn show_mobile(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    if !state.mobile_chat_open {
        render_mobile_friend_list(ui, state, palette);
    } else {
        render_mobile_chat_detail(ui, state, palette);
    }

    render_messenger_modals(ui.ctx(), state, palette, true);
}

// ───────────────────────── Desktop Left Sidebar ─────────────────────────

fn render_desktop_sidebar(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    ui.spacing_mut().item_spacing = Vec2::ZERO;

    // A. Self-status header
    Frame::new()
        .fill(palette.sidebar)
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;

                // Clickable self profile + status block
                let self_char = state
                    .identity
                    .nickname
                    .chars()
                    .next()
                    .unwrap_or('林');
                let status = if state.identity.p2p_enabled {
                    state.identity.online_status
                } else {
                    OnlineStatus::Offline
                };
                let status_dot = status_color(palette, status);
                let status_text = if !state.identity.p2p_enabled {
                    "离线 · P2P 已关闭".to_owned()
                } else {
                    match status {
                        OnlineStatus::Online => "在线 · Tox DHT".to_owned(),
                        OnlineStatus::Away => "离开 · Tox DHT".to_owned(),
                        OnlineStatus::Busy => "忙碌 · Tox DHT".to_owned(),
                        OnlineStatus::Offline => "离线 · 隐身模式".to_owned(),
                    }
                };
                let status_text_color = if !state.identity.p2p_enabled {
                    palette.text_muted
                } else if status == OnlineStatus::Online && !palette.is_dark {
                    palette.text_secondary
                } else {
                    status_dot
                };

                let profile_w = (ui.available_width() - 42.0).max(120.0);
                let (profile_rect, profile_resp) =
                    ui.allocate_exact_size(vec2(profile_w, 38.0), Sense::click());
                if ui.is_rect_visible(profile_rect) {
                    if profile_resp.hovered() {
                        ui.painter().rect_filled(
                            profile_rect.expand2(vec2(4.0, 2.0)),
                            radius::sm(),
                            palette.surface_hover,
                        );
                    }
                    let avatar_rect =
                        Rect::from_min_size(pos2(profile_rect.left(), profile_rect.top() + 1.0), Vec2::splat(36.0));
                    paint_circle_avatar(
                        ui.painter(),
                        avatar_rect,
                        self_char,
                        palette.primary,
                        palette.on_accent,
                        None,
                        Some((status_dot, palette.sidebar)),
                    );

                    let text_x = avatar_rect.right() + 10.0;
                    ui.painter().text(
                        pos2(text_x, profile_rect.top() + 9.0),
                        Align2::LEFT_CENTER,
                        &state.identity.nickname,
                        typography::font_label(),
                        palette.text_primary,
                    );
                    ui.painter().text(
                        pos2(text_x, profile_rect.bottom() - 9.0),
                        Align2::LEFT_CENTER,
                        &status_text,
                        typography::font_caption(),
                        status_text_color,
                    );
                }
                if profile_resp.on_hover_text("点击切换在线状态").clicked() {
                    let next = cycle_status(state.identity.online_status);
                    state.identity.set_status(next);
                    state.show_toast(format!("当前状态已切换为：{}", next.label_zh()));
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button_sized(ui, palette, IconKind::QrCode, 32.0, 16.0, "我的 Tox ID 二维码")
                        .clicked()
                    {
                        state.tox_qr_modal_open = true;
                    }
                });
            });
        });
    divider(ui, palette);

    // B. Search + Add Friend + Friend Request Banner
    let search_id = Id::new(ID_FRIEND_SEARCH);
    let mut query = ui
        .ctx()
        .data(|d| d.get_temp::<String>(search_id))
        .unwrap_or_default();

    Frame::new()
        .fill(palette.sidebar)
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 10.0);

            ui.horizontal(|ui| {
                let search_w = (ui.available_width() - 40.0).max(120.0);
                ui.allocate_ui(vec2(search_w, 32.0), |ui| {
                    search_input(ui, palette, &mut query, "搜索好友...", None);
                });
                if icon_button_sized(ui, palette, IconKind::UserPlus, 32.0, 16.0, "添加好友").clicked()
                {
                    state.add_friend_modal_open = true;
                    ui.ctx()
                        .data_mut(|d| d.remove_temp::<String>(Id::new(ID_ADD_FRIEND_ERROR)));
                }
            });

            let req_count = state.messenger.friend_requests.len();
            if req_count > 0 && friend_request_banner(ui, palette, req_count).clicked() {
                state.friend_requests_modal_open = true;
            }
        });
    ui.ctx().data_mut(|d| d.insert_temp(search_id, query.clone()));
    divider(ui, palette);

    // C. Scrollable Friend List
    let query_lower = query.trim().to_lowercase();
    let selected_id = state.messenger.selected_friend_id.clone();
    let mut clicked_friend: Option<String> = None;

    ScrollArea::vertical()
        .id_salt("messenger_desktop_friend_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Frame::new()
                .fill(palette.sidebar)
                .inner_margin(Margin::same(8))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    let mut shown = 0usize;
                    for friend in &state.messenger.friends {
                        if !query_lower.is_empty()
                            && !friend.name.to_lowercase().contains(&query_lower)
                            && !friend.last_preview.to_lowercase().contains(&query_lower)
                        {
                            continue;
                        }
                        shown += 1;
                        let is_selected = selected_id.as_deref() == Some(friend.id.as_str());
                        if render_friend_row(ui, palette, friend, is_selected).clicked() {
                            clicked_friend = Some(friend.id.clone());
                        }
                    }
                    if shown == 0 {
                        ui.add_space(24.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                typography::caption("未找到匹配的好友或设备")
                                    .color(palette.text_muted),
                            );
                        });
                    }
                });
        });

    if let Some(fid) = clicked_friend {
        let _ = state.messenger.select_friend(&fid);
    }
}

fn friend_request_banner(ui: &mut Ui, palette: &ThemePalette, count: usize) -> Response {
    let w = ui.available_width().max(120.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let bg = if resp.hovered() {
            palette.surface_active
        } else if palette.is_dark {
            palette.surface_hover
        } else {
            palette.surface
        };
        let painter = ui.painter();
        painter.rect(rect, radius::sm(), bg, palette.stroke_strong(), StrokeKind::Inside);

        let cy = rect.center().y;
        painter.circle_filled(pos2(rect.left() + 14.0, cy), 3.5, palette.primary);
        painter.text(
            pos2(rect.left() + 24.0, cy),
            Align2::LEFT_CENTER,
            format!("好友请求 ({count})"),
            typography::font_label_sm(),
            palette.text_primary,
        );
        let chev_rect = Rect::from_center_size(pos2(rect.right() - 14.0, cy), Vec2::splat(13.0));
        paint_icon(painter, chev_rect, IconKind::ChevronRight, palette.text_secondary);
    }
    resp
}

fn render_friend_row(
    ui: &mut Ui,
    palette: &ThemePalette,
    friend: &Friend,
    selected: bool,
) -> Response {
    let w = ui.available_width().max(160.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 54.0), Sense::click());

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let bg = if selected {
            if palette.is_dark {
                palette.surface_active
            } else {
                palette.surface
            }
        } else if resp.hovered() {
            palette.surface_hover
        } else {
            Color32::TRANSPARENT
        };
        let stroke = if selected {
            if palette.is_dark {
                palette.stroke_subtle()
            } else {
                palette.stroke_strong()
            }
        } else {
            Stroke::NONE
        };
        if bg != Color32::TRANSPARENT || stroke != Stroke::NONE {
            painter.rect(rect, radius::md(), bg, stroke, StrokeKind::Inside);
        }

        // Crisp 2px #3B82F6 left accent bar on active row
        if selected {
            let bar = Rect::from_min_max(
                pos2(rect.left() + 1.0, rect.top() + 4.0),
                pos2(rect.left() + 3.0, rect.bottom() - 4.0),
            );
            painter.rect_filled(bar, CornerRadius::same(1), palette.primary);
        }

        let ring_bg = if bg == Color32::TRANSPARENT {
            palette.sidebar
        } else {
            bg
        };

        // 36px circular avatar
        let avatar_rect = Rect::from_center_size(pos2(rect.left() + 28.0, rect.center().y), Vec2::splat(36.0));
        paint_friend_avatar(painter, palette, friend, avatar_rect, Some(ring_bg));

        // Text area
        let text_left = avatar_rect.right() + 10.0;
        let text_right = rect.right() - 10.0;
        let top_y = rect.top() + 16.0;
        let bot_y = rect.bottom() - 15.0;

        // Time on top-right
        let time_galley = painter.layout_no_wrap(
            friend.last_time.clone(),
            typography::font_mono_sm(),
            palette.text_secondary,
        );
        let time_w = time_galley.size().x;
        painter.galley(
            pos2(text_right - time_w, top_y - time_galley.size().y * 0.5),
            time_galley,
            palette.text_secondary,
        );

        // Name on top-left (clipped cleanly)
        let name_color = if friend.status == OnlineStatus::Offline {
            palette.text_secondary
        } else {
            palette.text_primary
        };
        let name_max_w = (text_right - time_w - 8.0 - text_left).max(40.0);
        let name_str = truncate_to_width(painter, &friend.name, typography::font_label(), name_max_w);
        painter.text(
            pos2(text_left, top_y),
            Align2::LEFT_CENTER,
            name_str,
            typography::font_label(),
            name_color,
        );

        // Right badge on bottom row (own device pill or unread numeric badge)
        let mut badge_w = 0.0;
        if friend.is_own_device {
            let tag_galley = painter.layout_no_wrap(
                "自有设备".to_owned(),
                typography::font_caption(),
                palette.text_secondary,
            );
            let pill_w = tag_galley.size().x + 10.0;
            let pill_h = 17.0;
            let pill_rect = Rect::from_min_size(
                pos2(text_right - pill_w, bot_y - pill_h * 0.5),
                vec2(pill_w, pill_h),
            );
            painter.rect(
                pill_rect,
                radius::xs(),
                palette.surface,
                palette.stroke_subtle(),
                StrokeKind::Inside,
            );
            painter.galley(
                pos2(
                    pill_rect.center().x - tag_galley.size().x * 0.5,
                    pill_rect.center().y - tag_galley.size().y * 0.5,
                ),
                tag_galley,
                palette.text_secondary,
            );
            badge_w = pill_w + 6.0;
        } else if friend.unread > 0 {
            let label = if friend.unread > 99 {
                "99+".to_owned()
            } else {
                friend.unread.to_string()
            };
            let g = painter.layout_no_wrap(label, typography::font_label_sm(), palette.on_accent);
            let bh = 16.0;
            let bw = (g.size().x + 8.0).max(bh);
            let b_rect = Rect::from_min_size(pos2(text_right - bw, bot_y - bh * 0.5), vec2(bw, bh));
            painter.rect_filled(b_rect, radius::pill(), palette.primary);
            painter.galley(
                pos2(b_rect.center().x - g.size().x * 0.5, b_rect.center().y - g.size().y * 0.5),
                g,
                palette.on_accent,
            );
            badge_w = bw + 6.0;
        }

        // Preview on bottom-left
        let prev_max_w = (text_right - badge_w - text_left).max(40.0);
        let prev_str = truncate_to_width(
            painter,
            &friend.last_preview,
            typography::font_caption(),
            prev_max_w,
        );
        painter.text(
            pos2(text_left, bot_y),
            Align2::LEFT_CENTER,
            prev_str,
            typography::font_caption(),
            palette.text_secondary,
        );
    }

    resp
}

// ───────────────────────── Desktop Main Chat Area ─────────────────────────

fn render_desktop_chat_area(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    let Some(friend_snapshot) = state.messenger.selected_friend().cloned() else {
        ui.centered_and_justified(|ui| {
            ui.vertical_centered(|ui| {
                ui.label(typography::section_title("请选择一位好友开始加密对话").color(palette.text_secondary));
                ui.add_space(6.0);
                ui.label(
                    typography::caption("所有消息与文件均通过 Tox 协议端到端加密传输")
                        .color(palette.text_muted),
                );
            });
        });
        return;
    };

    let drawer_id = Id::new(ID_RIGHT_DRAWER);
    let mut drawer_mode = ui
        .ctx()
        .data(|d| d.get_temp::<RightDrawerMode>(drawer_id))
        .unwrap_or(RightDrawerMode::None);

    // 1. 56px Chat Header
    TopBottomPanel::top("keymesh_messenger_chat_header")
        .exact_height(56.0)
        .frame(
            Frame::new()
                .fill(palette.surface)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::symmetric(16, 0)),
        )
        .show_inside(ui, |ui| {
            let hdr_rect = ui.max_rect();
            ui.painter().line_segment(
                [
                    pos2(hdr_rect.left(), hdr_rect.bottom() - 0.5),
                    pos2(hdr_rect.right(), hdr_rect.bottom() - 0.5),
                ],
                palette.stroke_subtle(),
            );

            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;

                // Peer name
                ui.label(
                    typography::section_title(&friend_snapshot.name).color(palette.text_primary),
                );

                // Status dot + label
                let s_color = status_color(palette, friend_snapshot.status);
                let (dot_r, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                ui.painter().circle_filled(dot_r.center(), 3.5, s_color);
                ui.label(
                    typography::label_sm(friend_snapshot.status.label_zh()).color(
                        if friend_snapshot.status == OnlineStatus::Online && !palette.is_dark {
                            palette.text_secondary
                        } else {
                            s_color
                        },
                    ),
                );

                // Green pill "Tox E2E 加密"
                render_e2e_pill(ui, palette);

                // Right actions
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;

                    // 好友详情
                    let info_active = drawer_mode == RightDrawerMode::Details;
                    if header_toggle_icon_button(ui, palette, IconKind::Info, "好友详情", info_active)
                        .clicked()
                    {
                        drawer_mode = if info_active {
                            RightDrawerMode::None
                        } else {
                            RightDrawerMode::Details
                        };
                    }

                    // 文件记录
                    let files_active = drawer_mode == RightDrawerMode::Files;
                    if header_toggle_icon_button(ui, palette, IconKind::Folder, "文件记录", files_active)
                        .clicked()
                    {
                        drawer_mode = if files_active {
                            RightDrawerMode::None
                        } else {
                            RightDrawerMode::Files
                        };
                    }

                    // 语音通话 (green-accent button)
                    if voice_call_header_button(ui, palette).clicked() {
                        start_call_with_friend(state, &friend_snapshot);
                    }
                });
            });
        });

    ui.ctx().data_mut(|d| d.insert_temp(drawer_id, drawer_mode));

    // Optional right context drawer (文件记录 / 好友详情)
    if drawer_mode != RightDrawerMode::None {
        SidePanel::right("keymesh_messenger_right_drawer")
            .exact_width(260.0)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(palette.sidebar)
                    .stroke(Stroke::NONE)
                    .inner_margin(Margin::same(14)),
            )
            .show_inside(ui, |ui| {
                let r = ui.max_rect();
                ui.painter().line_segment(
                    [pos2(r.left() + 0.5, r.top()), pos2(r.left() + 0.5, r.bottom())],
                    palette.stroke_subtle(),
                );
                let close = render_right_drawer(ui, state, palette, &friend_snapshot, drawer_mode);
                if close {
                    ui.ctx()
                        .data_mut(|d| d.insert_temp(drawer_id, RightDrawerMode::None));
                }
            });
    }

    // 2. Bottom Composer
    TopBottomPanel::bottom("keymesh_messenger_composer")
        .frame(
            Frame::new()
                .fill(palette.surface)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::same(12)),
        )
        .show_inside(ui, |ui| {
            let r = ui.max_rect();
            ui.painter().line_segment(
                [pos2(r.left(), r.top() + 0.5), pos2(r.right(), r.top() + 0.5)],
                palette.stroke_subtle(),
            );
            render_desktop_composer(ui, state, palette, &friend_snapshot.id);
        });

    // 3. Scrollable Message Stream
    CentralPanel::default()
        .frame(
            Frame::new()
                .fill(palette.canvas)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::ZERO),
        )
        .show_inside(ui, |ui| {
            render_message_stream(ui, state, palette, &friend_snapshot, false);
        });
}

fn render_e2e_pill(ui: &mut Ui, palette: &ThemePalette) {
    let text = "Tox E2E 加密";
    let fg = if palette.is_dark {
        palette.security
    } else {
        palette.text_primary
    };
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), typography::font_label_sm(), fg);
    let desired = vec2(galley.size().x + 30.0, 22.0);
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
        let icon_rect = Rect::from_center_size(pos2(rect.left() + 13.0, rect.center().y), Vec2::splat(11.0));
        paint_icon(ui.painter(), icon_rect, IconKind::Lock, palette.security);
        ui.painter().galley(
            pos2(rect.left() + 22.0, rect.center().y - galley.size().y * 0.5),
            galley,
            fg,
        );
    }
}

fn voice_call_header_button(ui: &mut Ui, palette: &ThemePalette) -> Response {
    let fg = if palette.is_dark {
        palette.security
    } else {
        palette.text_primary
    };
    let galley = ui
        .painter()
        .layout_no_wrap("语音通话".to_owned(), typography::font_label_sm(), fg);
    let desired = vec2(galley.size().x + 38.0, 32.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    if ui.is_rect_visible(rect) {
        let bg = if resp.hovered() {
            palette.surface_hover
        } else if palette.is_dark {
            palette.input
        } else {
            palette.surface
        };
        let border = if palette.is_dark {
            palette.tint(palette.security, 135)
        } else {
            palette.border_strong
        };
        ui.painter()
            .rect(rect, radius::sm(), bg, Stroke::new(1.0, border), StrokeKind::Inside);
        let icon_rect = Rect::from_center_size(pos2(rect.left() + 16.0, rect.center().y), Vec2::splat(14.0));
        paint_icon(ui.painter(), icon_rect, IconKind::Phone, palette.security);
        ui.painter().galley(
            pos2(rect.left() + 28.0, rect.center().y - galley.size().y * 0.5),
            galley,
            fg,
        );
    }
    resp.on_hover_text("发起 WebRTC 端到端加密语音通话")
}

fn header_toggle_icon_button(
    ui: &mut Ui,
    palette: &ThemePalette,
    icon: IconKind,
    tooltip: &str,
    active: bool,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let (bg, border, fg) = if active {
            (palette.surface_active, palette.primary, palette.primary)
        } else if resp.hovered() {
            (palette.surface_hover, palette.border_strong, palette.text_primary)
        } else {
            (
                if palette.is_dark { palette.input } else { palette.surface },
                palette.border_subtle,
                palette.text_secondary,
            )
        };
        ui.painter()
            .rect(rect, radius::sm(), bg, Stroke::new(1.0, border), StrokeKind::Inside);
        paint_icon(
            ui.painter(),
            Rect::from_center_size(rect.center(), Vec2::splat(15.0)),
            icon,
            fg,
        );
    }
    resp.on_hover_text(tooltip)
}

fn render_right_drawer(
    ui: &mut Ui,
    state: &mut AppState,
    palette: &ThemePalette,
    friend: &Friend,
    mode: RightDrawerMode,
) -> bool {
    let mut should_close = false;
    ui.horizontal(|ui| {
        let title = match mode {
            RightDrawerMode::Files => "会话文件记录",
            RightDrawerMode::Details => "好友详情与加密指纹",
            RightDrawerMode::None => "",
        };
        ui.label(typography::section_title(title).color(palette.text_primary));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_button_sized(ui, palette, IconKind::X, 24.0, 12.0, "关闭").clicked() {
                should_close = true;
            }
        });
    });
    ui.add_space(8.0);
    divider(ui, palette);
    ui.add_space(10.0);

    match mode {
        RightDrawerMode::Files => {
            let files: Vec<&FileTransferPayload> = friend
                .messages
                .iter()
                .filter_map(|m| match &m.kind {
                    MessageKind::FileTransfer(ft) => Some(ft),
                    _ => None,
                })
                .collect();

            if files.is_empty() {
                ui.label(typography::caption("暂无 P2P 文件传输记录").color(palette.text_muted));
            } else {
                ScrollArea::vertical()
                    .id_salt("messenger_drawer_files")
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 8.0;
                        for ft in files {
                            Frame::new()
                                .fill(palette.surface)
                                .stroke(palette.stroke_subtle())
                                .corner_radius(radius::sm())
                                .inner_margin(Margin::same(10))
                                .show(ui, |ui| {
                                    ui.label(
                                        typography::label(&ft.file_name)
                                            .color(palette.text_primary),
                                    );
                                    ui.label(
                                        typography::mono_sm(format!(
                                            "{} · {}",
                                            ft.size_label(),
                                            transfer_status_short(&ft.status)
                                        ))
                                        .color(palette.text_secondary),
                                    );
                                });
                        }
                    });
            }
        }
        RightDrawerMode::Details => {
            ui.vertical_centered(|ui| {
                let (av_rect, _) = ui.allocate_exact_size(Vec2::splat(56.0), Sense::hover());
                paint_friend_avatar(ui.painter(), palette, friend, av_rect, Some(palette.sidebar));
                ui.add_space(8.0);
                ui.label(typography::section_title(&friend.name).color(palette.text_primary));
                ui.label(
                    typography::caption(format!("状态：{}", friend.status.label_zh()))
                        .color(status_color(palette, friend.status)),
                );
            });
            ui.add_space(12.0);
            divider(ui, palette);
            ui.add_space(10.0);
            ui.label(typography::label_sm("端到端公钥指纹 (X25519)").color(palette.text_secondary));
            ui.add_space(4.0);
            Frame::new()
                .fill(palette.input)
                .stroke(palette.stroke_subtle())
                .corner_radius(radius::sm())
                .inner_margin(Margin::same(8))
                .show(ui, |ui| {
                    let fp = derive_friend_fingerprint(&friend.id);
                    ui.label(typography::mono_sm(fp).color(palette.text_primary));
                });
            ui.add_space(12.0);
            if security_button(ui, palette, "发起加密语音通话", Some(IconKind::Phone)).clicked() {
                start_call_with_friend(state, friend);
            }
            ui.add_space(8.0);
            if secondary_button(ui, palette, "分享保险库记录", Some(IconKind::KeyRound)).clicked() {
                state.share_vault_picker_open = true;
            }
        }
        RightDrawerMode::None => {}
    }

    should_close
}

// ───────────────────────── Message Stream (Desktop & Mobile) ─────────────────────────

enum TransferAction {
    Accept(String),
    TogglePause(String),
    Cancel(String),
    OpenFolder,
}

fn render_message_stream(
    ui: &mut Ui,
    state: &mut AppState,
    palette: &ThemePalette,
    friend: &Friend,
    mobile: bool,
) {
    let mut transfer_action: Option<TransferAction> = None;
    let mut open_url_req: Option<String> = None;
    let mut save_cred_req: Option<SharedCredentialPayload> = None;

    let pad_x = if mobile { 12 } else { 24 };
    let pad_y = if mobile { 12 } else { 20 };

    ScrollArea::vertical()
        .id_salt(if mobile {
            "messenger_mobile_stream"
        } else {
            "messenger_desktop_stream"
        })
        .stick_to_bottom(true)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Frame::new()
                .fill(palette.canvas)
                .inner_margin(Margin::symmetric(pad_x, pad_y))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = if mobile { 12.0 } else { 14.0 };
                    let avail_w = ui.available_width().max(200.0);

                    if friend.messages.is_empty() {
                        ui.add_space(40.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                typography::body("暂无消息记录，发送第一条端到端加密消息吧。")
                                    .color(palette.text_muted),
                            );
                        });
                    }

                    for msg in &friend.messages {
                        match &msg.kind {
                            MessageKind::Text(text) => {
                                render_text_bubble(
                                    ui,
                                    palette,
                                    friend,
                                    msg,
                                    text,
                                    avail_w,
                                    mobile,
                                );
                            }
                            MessageKind::FileTransfer(ft) => {
                                if let Some(act) = render_file_transfer_card(
                                    ui,
                                    palette,
                                    friend,
                                    msg,
                                    ft,
                                    avail_w,
                                    mobile,
                                ) {
                                    transfer_action = Some(act);
                                }
                            }
                            MessageKind::SharedCredential(cred) => {
                                let (open_u, save_c) = render_shared_credential_card(
                                    ui,
                                    palette,
                                    friend,
                                    msg,
                                    cred,
                                    avail_w,
                                    mobile,
                                );
                                if let Some(u) = open_u {
                                    open_url_req = Some(u);
                                }
                                if let Some(c) = save_c {
                                    save_cred_req = Some(c);
                                }
                            }
                            MessageKind::CallLog { summary } => {
                                render_call_log_pill(ui, palette, summary);
                            }
                        }
                    }
                });
        });

    // Apply deferred actions safely outside the friend borrow
    if let Some(act) = transfer_action {
        match act {
            TransferAction::Accept(mid) => {
                if state.messenger.accept_transfer(&friend.id, &mid).is_ok() {
                    state.show_toast("已开始 P2P 文件传输");
                }
            }
            TransferAction::TogglePause(mid) => {
                let _ = state.messenger.toggle_transfer_pause(&friend.id, &mid);
            }
            TransferAction::Cancel(mid) => {
                if state.messenger.cancel_transfer(&friend.id, &mid).is_ok() {
                    state.show_toast("已取消文件传输");
                }
            }
            TransferAction::OpenFolder => {
                if !state.clipboard.dry_run {
                    if let Some(dir) = dirs::download_dir().or_else(dirs::home_dir) {
                        let _ = open::that_detached(dir);
                    }
                }
                state.show_toast("已打开本地接收文件夹");
            }
        }
    }
    if let Some(url) = open_url_req {
        state.open_url(&url);
    }
    if let Some(cred) = save_cred_req {
        state.save_shared_credential_to_vault(&cred);
    }
}

fn render_text_bubble(
    ui: &mut Ui,
    palette: &ThemePalette,
    friend: &Friend,
    msg: &ChatMessage,
    text: &str,
    avail_w: f32,
    mobile: bool,
) {
    let max_bubble_w = if mobile {
        (avail_w * 0.85).max(160.0)
    } else {
        (avail_w * 0.62).min(480.0).max(180.0)
    };

    let (fill, stroke) = if msg.outgoing {
        (palette.outgoing_bubble, Stroke::new(1.0, palette.outgoing_border))
    } else {
        (palette.surface, palette.stroke_subtle())
    };

    let meta_text = if msg.outgoing {
        match msg.delivery {
            DeliveryState::Delivered => format!("{} 已送达", msg.time),
            DeliveryState::Sending => format!("{} 发送中", msg.time),
            DeliveryState::QueuedOffline => format!("{} 等待送达", msg.time),
        }
    } else {
        msg.time.clone()
    };
    let meta_color = if msg.outgoing && msg.delivery == DeliveryState::QueuedOffline {
        palette.warning
    } else if msg.outgoing && palette.is_dark {
        palette.text_primary
    } else {
        palette.text_secondary
    };

    let text_galley = ui.painter().layout(
        text.to_owned(),
        typography::font_body(),
        palette.text_primary,
        max_bubble_w,
    );
    let meta_galley = ui.painter().layout_no_wrap(
        meta_text.clone(),
        typography::font_mono_sm(),
        meta_color,
    );
    let inner_w = text_galley
        .size()
        .x
        .max(meta_galley.size().x)
        .min(max_bubble_w)
        .max(48.0);

    if msg.outgoing {
        ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
            Frame::new()
                .fill(fill)
                .stroke(stroke)
                .corner_radius(radius::md())
                .inner_margin(Margin::symmetric(12, 9))
                .show(ui, |ui| {
                    ui.set_width(inner_w);
                    ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.add(
                            egui::Label::new(typography::body(text).color(palette.text_primary))
                                .wrap(),
                        );
                        ui.allocate_ui_with_layout(
                            vec2(inner_w, 16.0),
                            Layout::right_to_left(Align::Center),
                            |ui| {
                                ui.label(typography::mono_sm(&meta_text).color(meta_color));
                            },
                        );
                    });
                });
        });
    } else {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            if !mobile {
                let (av_rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                paint_friend_avatar(ui.painter(), palette, friend, av_rect, None);
            }
            Frame::new()
                .fill(fill)
                .stroke(stroke)
                .corner_radius(radius::md())
                .inner_margin(Margin::symmetric(12, 9))
                .show(ui, |ui| {
                    ui.set_width(inner_w);
                    ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.add(
                            egui::Label::new(typography::body(text).color(palette.text_primary))
                                .wrap(),
                        );
                        ui.allocate_ui_with_layout(
                            vec2(inner_w, 16.0),
                            Layout::right_to_left(Align::Center),
                            |ui| {
                                ui.label(typography::mono_sm(&meta_text).color(meta_color));
                            },
                        );
                    });
                });
        });
    }
}

fn render_file_transfer_card(
    ui: &mut Ui,
    palette: &ThemePalette,
    friend: &Friend,
    msg: &ChatMessage,
    ft: &FileTransferPayload,
    avail_w: f32,
    mobile: bool,
) -> Option<TransferAction> {
    let mut action: Option<TransferAction> = None;
    let card_w = if mobile {
        (avail_w * 0.88).min(320.0)
    } else {
        290.0_f32.min(avail_w - 40.0)
    };

    let card_bg = if mobile && msg.outgoing {
        palette.outgoing_bubble
    } else {
        palette.surface
    };
    let card_stroke = if mobile && msg.outgoing {
        Stroke::new(1.0, palette.outgoing_border)
    } else {
        palette.stroke_strong()
    };

    let draw_card = |ui: &mut Ui, action: &mut Option<TransferAction>| {
        Frame::new()
            .fill(card_bg)
            .stroke(card_stroke)
            .corner_radius(radius::md())
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_width((card_w - 24.0).max(160.0));
                ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                    ui.spacing_mut().item_spacing.y = 9.0;

                    // Header row: file icon + filename & speed/status
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        let icon_box_bg = if palette.is_dark {
                            palette.input
                        } else {
                            palette.canvas
                        };
                        let (box_rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                        ui.painter().rect(
                            box_rect,
                            radius::sm(),
                            icon_box_bg,
                            palette.stroke_subtle(),
                            StrokeKind::Inside,
                        );
                        paint_icon(
                            ui.painter(),
                            Rect::from_center_size(box_rect.center(), Vec2::splat(16.0)),
                            IconKind::File,
                            palette.primary,
                        );

                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.add(
                                egui::Label::new(
                                    typography::label(&ft.file_name).color(palette.text_primary),
                                )
                                .truncate(),
                            );
                            let subtitle = match ft.status {
                                TransferStatus::WaitingAccept => {
                                    format!("{} · 等待接收", ft.size_label())
                                }
                                TransferStatus::Transferring { speed_mbps, .. } => {
                                    format!("{} · P2P 直连 {:.1} MB/s", ft.size_label(), speed_mbps)
                                }
                                TransferStatus::Paused { .. } => {
                                    format!("{} · 已暂停", ft.size_label())
                                }
                                TransferStatus::Completed => {
                                    format!("{} · P2P 已送达", ft.size_label())
                                }
                                TransferStatus::Cancelled => {
                                    format!("{} · 已取消", ft.size_label())
                                }
                            };
                            ui.add(
                                egui::Label::new(
                                    typography::mono_sm(subtitle).color(palette.text_secondary),
                                )
                                .truncate(),
                            );
                        });
                    });

                    // 4px progress bar
                    let frac = (ft.status.progress_percent() / 100.0).clamp(0.0, 1.0);
                    let bar_color = match ft.status {
                        TransferStatus::Completed => palette.security,
                        TransferStatus::Paused { .. } => palette.warning,
                        TransferStatus::Cancelled => palette.text_muted,
                        _ => palette.primary,
                    };
                    progress_bar_thin(ui, palette, frac, bar_color);

                    // Footer row: percentage + interactive buttons
                    ui.horizontal(|ui| {
                        let pct_label = match ft.status {
                            TransferStatus::WaitingAccept => "等待确认".to_owned(),
                            TransferStatus::Transferring { progress, .. }
                            | TransferStatus::Paused { progress } => {
                                format!("{:.0}%", progress.clamp(0.0, 100.0))
                            }
                            TransferStatus::Completed => "100% · 完成".to_owned(),
                            TransferStatus::Cancelled => "已中止".to_owned(),
                        };
                        ui.label(typography::mono_sm(pct_label).color(palette.text_secondary));

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            match ft.status {
                                TransferStatus::WaitingAccept => {
                                    if compact_pill_btn(
                                        ui,
                                        palette,
                                        "取消",
                                        palette.danger,
                                        palette.on_accent,
                                        None,
                                    )
                                    .clicked()
                                    {
                                        *action = Some(TransferAction::Cancel(msg.id.clone()));
                                    }
                                    if compact_pill_btn(
                                        ui,
                                        palette,
                                        "接收",
                                        palette.primary,
                                        palette.on_accent,
                                        None,
                                    )
                                    .clicked()
                                    {
                                        *action = Some(TransferAction::Accept(msg.id.clone()));
                                    }
                                }
                                TransferStatus::Transferring { .. } => {
                                    if compact_pill_btn(
                                        ui,
                                        palette,
                                        "取消",
                                        palette.danger,
                                        palette.on_accent,
                                        None,
                                    )
                                    .clicked()
                                    {
                                        *action = Some(TransferAction::Cancel(msg.id.clone()));
                                    }
                                    if compact_pill_btn(
                                        ui,
                                        palette,
                                        "暂停",
                                        palette.surface_hover,
                                        palette.text_primary,
                                        Some(palette.border_subtle),
                                    )
                                    .clicked()
                                    {
                                        *action = Some(TransferAction::TogglePause(msg.id.clone()));
                                    }
                                }
                                TransferStatus::Paused { .. } => {
                                    if compact_pill_btn(
                                        ui,
                                        palette,
                                        "取消",
                                        palette.danger,
                                        palette.on_accent,
                                        None,
                                    )
                                    .clicked()
                                    {
                                        *action = Some(TransferAction::Cancel(msg.id.clone()));
                                    }
                                    if compact_pill_btn(
                                        ui,
                                        palette,
                                        "继续",
                                        palette.primary,
                                        palette.on_accent,
                                        None,
                                    )
                                    .clicked()
                                    {
                                        *action = Some(TransferAction::TogglePause(msg.id.clone()));
                                    }
                                }
                                TransferStatus::Completed => {
                                    if compact_pill_btn(
                                        ui,
                                        palette,
                                        "打开文件夹",
                                        palette.surface_hover,
                                        palette.text_primary,
                                        Some(palette.border_subtle),
                                    )
                                    .clicked()
                                    {
                                        *action = Some(TransferAction::OpenFolder);
                                    }
                                }
                                TransferStatus::Cancelled => {}
                            }
                        });
                    });
                });
            });
    };

    if msg.outgoing {
        ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
            draw_card(ui, &mut action);
        });
    } else {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            if !mobile {
                let (av_rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                paint_friend_avatar(ui.painter(), palette, friend, av_rect, None);
            }
            draw_card(ui, &mut action);
        });
    }

    action
}

fn render_shared_credential_card(
    ui: &mut Ui,
    palette: &ThemePalette,
    friend: &Friend,
    msg: &ChatMessage,
    cred: &SharedCredentialPayload,
    avail_w: f32,
    mobile: bool,
) -> (Option<String>, Option<SharedCredentialPayload>) {
    let mut open_url: Option<String> = None;
    let mut save_cred: Option<SharedCredentialPayload> = None;

    let card_w = if mobile {
        avail_w
    } else {
        300.0_f32.min(avail_w - 40.0)
    };

    let draw_card =
        |ui: &mut Ui, open_url: &mut Option<String>, save_cred: &mut Option<SharedCredentialPayload>| {
            let inner = Frame::new()
                .fill(palette.surface)
                .stroke(palette.stroke_strong())
                .corner_radius(radius::md())
                .inner_margin(Margin {
                    left: 14,
                    right: 12,
                    top: 12,
                    bottom: 12,
                })
                .show(ui, |ui| {
                    ui.set_width((card_w - 26.0).max(180.0));
                    ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                        ui.spacing_mut().item_spacing.y = 8.0;

                        // Header: padlock + "加密凭证分享" + timestamp
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let (lock_rect, _) =
                                ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                            paint_icon(ui.painter(), lock_rect, IconKind::Lock, palette.security);
                            ui.label(
                                typography::label_sm("加密凭证分享").color(if palette.is_dark {
                                    palette.security
                                } else {
                                    palette.text_primary
                                }),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    typography::mono_sm(&msg.time).color(palette.text_secondary),
                                );
                            });
                        });

                        // Body: title, monospace URL, username + masked password
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 3.0;
                            ui.label(
                                typography::section_title(&cred.title).color(palette.text_primary),
                            );
                            ui.add(
                                egui::Label::new(
                                    typography::mono_code(&cred.url).color(palette.text_secondary),
                                )
                                .truncate(),
                            )
                            .on_hover_text(&cred.url);
                            ui.label(
                                typography::mono_sm(format!("{}  ·  ••••••••••••", cred.username))
                                    .color(palette.text_secondary),
                            );
                        });

                        // Divider + 2 equal-width action buttons
                        divider(ui, palette);

                        let gap = 8.0;
                        let btn_w = ((ui.available_width() - gap) * 0.5).max(80.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            let open_label = if mobile { "打开链接" } else { "一键打开链接" };
                            let save_label = if mobile { "存入保险库" } else { "存入我的保险库" };

                            if full_width_card_button(
                                ui,
                                palette,
                                open_label,
                                btn_w,
                                false,
                            )
                            .clicked()
                            {
                                *open_url = Some(cred.url.clone());
                            }
                            if full_width_card_button(
                                ui,
                                palette,
                                save_label,
                                btn_w,
                                true,
                            )
                            .clicked()
                            {
                                *save_cred = Some(cred.clone());
                            }
                        });
                    });
                });

            // Crisp 2px #10B981 green left accent strip
            if ui.is_rect_visible(inner.response.rect) {
                let r = inner.response.rect;
                let bar = Rect::from_min_max(
                    pos2(r.left() + 1.0, r.top() + 3.0),
                    pos2(r.left() + 3.0, r.bottom() - 3.0),
                );
                ui.painter()
                    .rect_filled(bar, CornerRadius::same(1), palette.security);
            }
        };

    if msg.outgoing {
        ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
            draw_card(ui, &mut open_url, &mut save_cred);
        });
    } else if mobile {
        draw_card(ui, &mut open_url, &mut save_cred);
    } else {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let (av_rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
            paint_friend_avatar(ui.painter(), palette, friend, av_rect, None);
            draw_card(ui, &mut open_url, &mut save_cred);
        });
    }

    (open_url, save_cred)
}

fn render_call_log_pill(ui: &mut Ui, palette: &ThemePalette, summary: &str) {
    ui.vertical_centered(|ui| {
        let galley = ui
            .painter()
            .layout_no_wrap(summary.to_owned(), typography::font_mono_sm(), palette.text_secondary);
        let desired = vec2(galley.size().x + 38.0, 24.0);
        let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
        if ui.is_rect_visible(rect) {
            ui.painter().rect(
                rect,
                radius::pill(),
                palette.surface,
                palette.stroke_subtle(),
                StrokeKind::Inside,
            );
            let icon_rect =
                Rect::from_center_size(pos2(rect.left() + 16.0, rect.center().y), Vec2::splat(11.0));
            paint_icon(ui.painter(), icon_rect, IconKind::Phone, palette.security);
            ui.painter().galley(
                pos2(rect.left() + 26.0, rect.center().y - galley.size().y * 0.5),
                galley,
                palette.text_secondary,
            );
        }
    });
}

// ───────────────────────── Desktop Bottom Composer ─────────────────────────

fn render_desktop_composer(
    ui: &mut Ui,
    state: &mut AppState,
    palette: &ThemePalette,
    friend_id: &str,
) {
    ui.spacing_mut().item_spacing.y = 8.0;

    // 1. Toolbar: 发送文件 | 分享保险库记录 | quick emojis
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;

        if composer_tool_button(
            ui,
            palette,
            IconKind::Paperclip,
            "发送文件",
            palette.text_secondary,
        )
        .clicked()
        {
            trigger_send_file(state, friend_id);
        }

        if composer_tool_button(
            ui,
            palette,
            IconKind::KeyRound,
            "分享保险库记录",
            palette.security,
        )
        .clicked()
        {
            state.share_vault_picker_open = true;
        }

        // Subtle separator
        let (sep_r, _) = ui.allocate_exact_size(vec2(1.0, 16.0), Sense::hover());
        ui.painter().line_segment(
            [pos2(sep_r.center().x, sep_r.top()), pos2(sep_r.center().x, sep_r.bottom())],
            palette.stroke_subtle(),
        );

        for phrase in ["收到", "已核验", "稍后语音"] {
            if quick_phrase_chip(ui, palette, phrase).clicked() {
                state.chat_draft.push_str(phrase);
            }
        }
    });

    // 2. Multi-line input + Send button
    let focus_id = Id::new(ID_COMPOSER_FOCUSED);
    let was_focused = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(focus_id).unwrap_or(false));

    // Intercept Enter (without Shift) before TextEdit inserts a newline
    let send_via_enter = if was_focused {
        ui.ctx()
            .input_mut(|i| !i.modifiers.shift && i.consume_key(Modifiers::NONE, Key::Enter))
    } else {
        false
    };

    let mut send_clicked = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let send_btn_w = 84.0;
        let input_w = (ui.available_width() - send_btn_w - 10.0).max(120.0);

        let border = if was_focused {
            Stroke::new(1.0, palette.primary)
        } else {
            palette.stroke_subtle()
        };

        Frame::new()
            .fill(palette.input)
            .stroke(border)
            .corner_radius(radius::sm())
            .inner_margin(Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.set_width((input_w - 20.0).max(100.0));
                let edit_resp = ui.add(
                    TextEdit::multiline(&mut state.chat_draft)
                        .frame(false)
                        .desired_rows(2)
                        .desired_width(f32::INFINITY)
                        .font(typography::font_body())
                        .text_color(palette.text_primary)
                        .hint_text(
                            RichText::new("输入加密消息，Enter 发送，Shift+Enter 换行...")
                                .font(typography::font_body())
                                .color(palette.text_muted),
                        ),
                );
                // NOTE: query focus BEFORE taking the ctx write-lock in `data_mut`
                // (calling `has_focus()` inside `data_mut` deadlocks the context RwLock).
                let has_focus = edit_resp.has_focus();
                ui.ctx().data_mut(|d| d.insert_temp(focus_id, has_focus));
            });

        if primary_button(ui, palette, "发送", Some(IconKind::Send)).clicked() {
            send_clicked = true;
        }
    });

    if send_via_enter || send_clicked {
        send_chat_draft(state, friend_id);
    }
}

fn composer_tool_button(
    ui: &mut Ui,
    palette: &ThemePalette,
    icon: IconKind,
    label: &str,
    icon_color: Color32,
) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), typography::font_label_sm(), palette.text_secondary);
    let desired = vec2(galley.size().x + 34.0, 26.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter()
                .rect_filled(rect, radius::sm(), palette.surface_hover);
        }
        let text_fg = if resp.hovered() {
            palette.text_primary
        } else {
            palette.text_secondary
        };
        let ic_fg = if resp.hovered() && icon_color == palette.text_secondary {
            palette.text_primary
        } else {
            icon_color
        };
        paint_icon(
            ui.painter(),
            Rect::from_center_size(pos2(rect.left() + 14.0, rect.center().y), Vec2::splat(14.0)),
            icon,
            ic_fg,
        );
        ui.painter().galley(
            pos2(rect.left() + 25.0, rect.center().y - galley.size().y * 0.5),
            galley,
            text_fg,
        );
    }
    resp
}

fn quick_phrase_chip(ui: &mut Ui, palette: &ThemePalette, phrase: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(
        phrase.to_owned(),
        typography::font_label_sm(),
        palette.text_secondary,
    );
    let desired = vec2(galley.size().x + 16.0, 22.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    if ui.is_rect_visible(rect) {
        let bg = if resp.hovered() {
            palette.surface_hover
        } else {
            palette.surface
        };
        ui.painter()
            .rect(rect, radius::pill(), bg, palette.stroke_subtle(), StrokeKind::Inside);
        let fg = if resp.hovered() {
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
    resp.on_hover_text(format!("插入快捷短语「{phrase}」"))
}

// ───────────────────────── Mobile M3 Friend List ─────────────────────────

fn render_mobile_friend_list(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    ui.spacing_mut().item_spacing = Vec2::ZERO;

    // 56px Top App Bar
    Frame::new()
        .fill(palette.sidebar)
        .inner_margin(Margin::symmetric(16, 10))
        .show(ui, |ui| {
            let header_w = ui.available_width();
            ui.allocate_ui_with_layout(
                vec2(header_w, 36.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                ui.set_min_size(vec2(header_w, 36.0));
                ui.label(typography::page_title("通讯").color(palette.text_primary));
                ui.add_space(8.0);
                let dot_c = if state.identity.p2p_enabled {
                    status_color(palette, state.identity.online_status)
                } else {
                    palette.text_muted
                };
                let (d_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                ui.painter().circle_filled(d_rect.center(), 3.5, dot_c);
                ui.label(
                    typography::caption(if state.identity.p2p_enabled {
                        "Tox DHT"
                    } else {
                        "离线"
                    })
                    .color(palette.text_secondary),
                );

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if icon_button_sized(ui, palette, IconKind::UserPlus, 32.0, 16.0, "添加好友")
                        .clicked()
                    {
                        state.add_friend_modal_open = true;
                    }
                    if icon_button_sized(ui, palette, IconKind::QrCode, 32.0, 16.0, "我的 Tox ID")
                        .clicked()
                    {
                        state.tox_qr_modal_open = true;
                    }
                });
                },
            );
        });
    divider(ui, palette);

    // Search + Friend Request Banner
    let search_id = Id::new(ID_FRIEND_SEARCH);
    let mut query = ui
        .ctx()
        .data(|d| d.get_temp::<String>(search_id))
        .unwrap_or_default();

    Frame::new()
        .fill(palette.canvas)
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            search_input(ui, palette, &mut query, "搜索好友或自有设备...", None);
            let req_count = state.messenger.friend_requests.len();
            if req_count > 0 && friend_request_banner(ui, palette, req_count).clicked() {
                state.friend_requests_modal_open = true;
            }
        });
    ui.ctx().data_mut(|d| d.insert_temp(search_id, query.clone()));

    // Scrollable Full-Width Friend Cards
    let query_lower = query.trim().to_lowercase();
    let mut open_friend: Option<String> = None;

    ScrollArea::vertical()
        .id_salt("messenger_mobile_friend_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Frame::new()
                .fill(palette.canvas)
                .inner_margin(Margin::symmetric(14, 4))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    for friend in &state.messenger.friends {
                        if !query_lower.is_empty()
                            && !friend.name.to_lowercase().contains(&query_lower)
                            && !friend.last_preview.to_lowercase().contains(&query_lower)
                        {
                            continue;
                        }
                        if render_mobile_friend_card(ui, palette, friend).clicked() {
                            open_friend = Some(friend.id.clone());
                        }
                    }
                    ui.add_space(8.0);
                });
        });

    if let Some(fid) = open_friend {
        let _ = state.messenger.select_friend(&fid);
        state.mobile_chat_open = true;
    }
}

fn render_mobile_friend_card(ui: &mut Ui, palette: &ThemePalette, friend: &Friend) -> Response {
    let w = ui.available_width().max(200.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 64.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let bg = if resp.hovered() {
            palette.surface_hover
        } else {
            palette.surface
        };
        painter.rect(rect, radius::md(), bg, palette.stroke_subtle(), StrokeKind::Inside);

        let av_rect =
            Rect::from_center_size(pos2(rect.left() + 32.0, rect.center().y), Vec2::splat(40.0));
        paint_friend_avatar(painter, palette, friend, av_rect, Some(bg));

        let left = av_rect.right() + 12.0;
        let right = rect.right() - 12.0;
        let top_y = rect.top() + 20.0;
        let bot_y = rect.bottom() - 19.0;

        let time_g = painter.layout_no_wrap(
            friend.last_time.clone(),
            typography::font_mono_sm(),
            palette.text_secondary,
        );
        let tw = time_g.size().x;
        painter.galley(
            pos2(right - tw, top_y - time_g.size().y * 0.5),
            time_g,
            palette.text_secondary,
        );

        let name_str = truncate_to_width(
            painter,
            &friend.name,
            typography::font_section_title(),
            (right - tw - 8.0 - left).max(60.0),
        );
        painter.text(
            pos2(left, top_y),
            Align2::LEFT_CENTER,
            name_str,
            typography::font_section_title(),
            if friend.status == OnlineStatus::Offline {
                palette.text_secondary
            } else {
                palette.text_primary
            },
        );

        let mut badge_w = 0.0;
        if friend.is_own_device {
            let tg = painter.layout_no_wrap(
                "自有设备".to_owned(),
                typography::font_caption(),
                palette.text_secondary,
            );
            let pw = tg.size().x + 10.0;
            let pr = Rect::from_min_size(pos2(right - pw, bot_y - 9.0), vec2(pw, 18.0));
            painter.rect(pr, radius::xs(), palette.canvas, palette.stroke_subtle(), StrokeKind::Inside);
            painter.galley(
                pos2(pr.center().x - tg.size().x * 0.5, pr.center().y - tg.size().y * 0.5),
                tg,
                palette.text_secondary,
            );
            badge_w = pw + 6.0;
        } else if friend.unread > 0 {
            let label = if friend.unread > 99 {
                "99+".to_owned()
            } else {
                friend.unread.to_string()
            };
            let g = painter.layout_no_wrap(label, typography::font_label_sm(), palette.on_accent);
            let bw = (g.size().x + 10.0).max(18.0);
            let br = Rect::from_min_size(pos2(right - bw, bot_y - 9.0), vec2(bw, 18.0));
            painter.rect_filled(br, radius::pill(), palette.primary);
            painter.galley(
                pos2(br.center().x - g.size().x * 0.5, br.center().y - g.size().y * 0.5),
                g,
                palette.on_accent,
            );
            badge_w = bw + 6.0;
        }

        let prev_str = truncate_to_width(
            painter,
            &friend.last_preview,
            typography::font_caption(),
            (right - badge_w - left).max(60.0),
        );
        painter.text(
            pos2(left, bot_y),
            Align2::LEFT_CENTER,
            prev_str,
            typography::font_caption(),
            palette.text_secondary,
        );
    }
    resp
}

// ───────────────────────── Mobile M3/M4 Chat Detail ─────────────────────────

fn render_mobile_chat_detail(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    let Some(friend) = state.messenger.selected_friend().cloned() else {
        state.mobile_chat_open = false;
        return;
    };

    let attach_id = Id::new(ID_MOBILE_ATTACH_OPEN);
    let mut attach_open = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(attach_id).unwrap_or(false));

    // 1. 56px Top App Bar
    TopBottomPanel::top("keymesh_mobile_chat_header")
        .exact_height(56.0)
        .frame(
            Frame::new()
                .fill(palette.sidebar)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::symmetric(12, 0)),
        )
        .show_inside(ui, |ui| {
            let r = ui.max_rect();
            ui.painter().line_segment(
                [pos2(r.left(), r.bottom() - 0.5), pos2(r.right(), r.bottom() - 0.5)],
                palette.stroke_subtle(),
            );
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;

                // Back button
                if icon_button_sized(ui, palette, IconKind::ArrowLeft, 32.0, 16.0, "返回好友列表")
                    .clicked()
                {
                    state.mobile_chat_open = false;
                }

                // Avatar 32px
                let (av_rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                paint_friend_avatar(ui.painter(), palette, &friend, av_rect, None);

                // Name + status
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.add(
                        egui::Label::new(
                            typography::label(&friend.name).color(palette.text_primary),
                        )
                        .truncate(),
                    );
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let s_col = status_color(palette, friend.status);
                        let (dr, _) = ui.allocate_exact_size(Vec2::splat(6.0), Sense::hover());
                        ui.painter().circle_filled(dr.center(), 3.0, s_col);
                        ui.label(
                            typography::caption(format!("{} · Tox E2E", friend.status.label_zh()))
                                .color(if palette.is_dark {
                                    s_col
                                } else {
                                    palette.text_secondary
                                }),
                        );
                    });
                });

                // Right green phone button
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (btn_r, resp) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
                    if ui.is_rect_visible(btn_r) {
                        let bg = if resp.hovered() {
                            palette.surface_hover
                        } else {
                            palette.surface
                        };
                        let border = if palette.is_dark {
                            palette.tint(palette.security, 130)
                        } else {
                            palette.border_strong
                        };
                        ui.painter().rect(
                            btn_r,
                            radius::sm(),
                            bg,
                            Stroke::new(1.0, border),
                            StrokeKind::Inside,
                        );
                        paint_icon(
                            ui.painter(),
                            Rect::from_center_size(btn_r.center(), Vec2::splat(16.0)),
                            IconKind::Phone,
                            palette.security,
                        );
                    }
                    if resp.on_hover_text("发起 WebRTC 语音通话").clicked() {
                        start_call_with_friend(state, &friend);
                    }
                });
            });
        });

    // 2. Bottom Composer (with optional attachment tray)
    TopBottomPanel::bottom("keymesh_mobile_chat_composer")
        .frame(
            Frame::new()
                .fill(palette.sidebar)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::same(10)),
        )
        .show_inside(ui, |ui| {
            let r = ui.max_rect();
            ui.painter().line_segment(
                [pos2(r.left(), r.top() + 0.5), pos2(r.right(), r.top() + 0.5)],
                palette.stroke_subtle(),
            );

            ui.spacing_mut().item_spacing.y = 8.0;

            if attach_open {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if secondary_button(ui, palette, "发送文件", Some(IconKind::Paperclip)).clicked()
                    {
                        attach_open = false;
                        trigger_send_file(state, &friend.id);
                    }
                    if secondary_button(ui, palette, "分享保险库记录", Some(IconKind::KeyRound))
                        .clicked()
                    {
                        attach_open = false;
                        state.share_vault_picker_open = true;
                    }
                });
            }

            let mut do_send = false;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;

                // Circular `+` button
                let (plus_r, plus_resp) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::click());
                if ui.is_rect_visible(plus_r) {
                    let bg = if attach_open {
                        palette.surface_active
                    } else if plus_resp.hovered() {
                        palette.surface_hover
                    } else {
                        palette.surface
                    };
                    let stroke = if attach_open {
                        Stroke::new(1.0, palette.primary)
                    } else {
                        palette.stroke_strong()
                    };
                    ui.painter()
                        .rect(plus_r, radius::pill(), bg, stroke, StrokeKind::Inside);
                    paint_icon(
                        ui.painter(),
                        Rect::from_center_size(plus_r.center(), Vec2::splat(16.0)),
                        if attach_open { IconKind::X } else { IconKind::Plus },
                        palette.text_primary,
                    );
                }
                if plus_resp.on_hover_text("发送文件或分享保险库记录").clicked() {
                    attach_open = !attach_open;
                }

                // Pill input field
                let input_w = (ui.available_width() - 44.0).max(100.0);
                Frame::new()
                    .fill(palette.input)
                    .stroke(palette.stroke_subtle())
                    .corner_radius(radius::pill())
                    .inner_margin(Margin::symmetric(12, 7))
                    .show(ui, |ui| {
                        ui.set_width((input_w - 24.0).max(80.0));
                        let resp = ui.add(
                            TextEdit::singleline(&mut state.chat_draft)
                                .frame(false)
                                .desired_width(f32::INFINITY)
                                .font(typography::font_body())
                                .text_color(palette.text_primary)
                                .hint_text(
                                    RichText::new("发送端到端加密消息...")
                                        .font(typography::font_body())
                                        .color(palette.text_muted),
                                ),
                        );
                        if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                            do_send = true;
                        }
                    });

                // Circular blue send button
                let (send_r, send_resp) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::click());
                if ui.is_rect_visible(send_r) {
                    let bg = if send_resp.hovered() {
                        palette.primary_hover
                    } else {
                        palette.primary
                    };
                    ui.painter().rect_filled(send_r, radius::pill(), bg);
                    paint_icon(
                        ui.painter(),
                        Rect::from_center_size(send_r.center(), Vec2::splat(16.0)),
                        IconKind::Send,
                        palette.on_accent,
                    );
                }
                if send_resp.on_hover_text("发送消息").clicked() {
                    do_send = true;
                }
            });

            if do_send {
                send_chat_draft(state, &friend.id);
            }
        });

    ui.ctx().data_mut(|d| d.insert_temp(attach_id, attach_open));

    // 3. Scrollable Message Stream
    CentralPanel::default()
        .frame(
            Frame::new()
                .fill(palette.canvas)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::ZERO),
        )
        .show_inside(ui, |ui| {
            render_message_stream(ui, state, palette, &friend, true);
        });
}

// ───────────────────────── Modals (QR, Add Friend, Requests, Vault Picker) ─────────────────────────

fn render_messenger_modals(
    ctx: &egui::Context,
    state: &mut AppState,
    palette: &ThemePalette,
    is_mobile: bool,
) {
    let any_open = state.tox_qr_modal_open
        || state.add_friend_modal_open
        || state.friend_requests_modal_open
        || state.share_vault_picker_open;

    if !any_open {
        return;
    }

    // Subtle darkened modal backdrop (no blur, native ultra-low-memory rule)
    let screen = ctx.content_rect();
    egui::Area::new(Id::new("keymesh_messenger_modal_backdrop"))
        .order(Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter()
                .rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(130));
            if resp.clicked() {
                state.tox_qr_modal_open = false;
                state.add_friend_modal_open = false;
                state.friend_requests_modal_open = false;
                state.share_vault_picker_open = false;
            }
        });

    let max_modal_w = if is_mobile {
        (screen.width() - 28.0).clamp(280.0, 360.0)
    } else {
        420.0
    };

    if state.tox_qr_modal_open {
        render_tox_qr_modal(ctx, state, palette, max_modal_w);
    } else if state.add_friend_modal_open {
        render_add_friend_modal(ctx, state, palette, max_modal_w);
    } else if state.friend_requests_modal_open {
        render_friend_requests_modal(ctx, state, palette, max_modal_w);
    } else if state.share_vault_picker_open {
        render_share_vault_picker_modal(ctx, state, palette, max_modal_w);
    }
}

fn render_tox_qr_modal(
    ctx: &egui::Context,
    state: &mut AppState,
    palette: &ThemePalette,
    modal_w: f32,
) {
    let tox_id = state.identity.tox_id();
    let qr_uri = state.identity.qr_uri();
    let qr = QrMatrix::encode_payload(&qr_uri);

    egui::Area::new(Id::new("keymesh_tox_qr_modal"))
        .order(Order::Foreground)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            Frame::new()
                .fill(palette.surface)
                .stroke(palette.stroke_strong())
                .corner_radius(radius::lg())
                .inner_margin(Margin::same(20))
                .show(ui, |ui| {
                    ui.set_width((modal_w - 40.0).max(240.0));
                    ui.spacing_mut().item_spacing.y = 12.0;

                    // Header
                    ui.horizontal(|ui| {
                        ui.label(
                            typography::section_title("我的 Tox ID 与二维码")
                                .color(palette.text_primary),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon_button_sized(ui, palette, IconKind::X, 26.0, 13.0, "关闭")
                                .clicked()
                            {
                                state.tox_qr_modal_open = false;
                            }
                        });
                    });

                    ui.label(
                        typography::caption(
                            "好友扫描二维码或粘贴下方 76 位 Tox ID 即可建立无服务器端到端加密连接",
                        )
                        .color(palette.text_secondary),
                    );

                    // Real QR code
                    ui.vertical_centered(|ui| {
                        Frame::new()
                            .fill(Color32::WHITE)
                            .stroke(palette.stroke_strong())
                            .corner_radius(radius::md())
                            .inner_margin(Margin::same(8))
                            .show(ui, |ui| {
                                paint_qr_matrix(ui, 184.0, qr.size, |x, y| qr.get(x, y));
                            });
                    });

                    // Full 76-hex ID box
                    ui.label(
                        typography::label_sm("完整 Tox ID (76 位十六进制，含校验和)")
                            .color(palette.text_secondary),
                    );
                    Frame::new()
                        .fill(palette.input)
                        .stroke(palette.stroke_subtle())
                        .corner_radius(radius::sm())
                        .inner_margin(Margin::same(10))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let wrapped = format_hex_lines(&tox_id, 38);
                            ui.label(typography::mono_code(wrapped).color(palette.text_primary));
                        });

                    // Actions
                    ui.horizontal(|ui| {
                        if primary_button(ui, palette, "复制 Tox ID", Some(IconKind::Copy)).clicked()
                        {
                            state.copy_plain(&tox_id, "Tox ID");
                        }
                        if secondary_button(ui, palette, "刷新防骚扰码", Some(IconKind::RefreshCw))
                            .clicked()
                        {
                            state.identity.regenerate_nospam();
                            state.show_toast("已生成新的防骚扰码 (Nospam)");
                        }
                    });
                });
        });
}

fn render_add_friend_modal(
    ctx: &egui::Context,
    state: &mut AppState,
    palette: &ThemePalette,
    modal_w: f32,
) {
    let err_id = Id::new(ID_ADD_FRIEND_ERROR);
    let mut err_msg = ui_temp_get_string(ctx, err_id);

    egui::Area::new(Id::new("keymesh_add_friend_modal"))
        .order(Order::Foreground)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            Frame::new()
                .fill(palette.surface)
                .stroke(palette.stroke_strong())
                .corner_radius(radius::lg())
                .inner_margin(Margin::same(20))
                .show(ui, |ui| {
                    ui.set_width((modal_w - 40.0).max(240.0));
                    ui.spacing_mut().item_spacing.y = 12.0;

                    ui.horizontal(|ui| {
                        ui.label(
                            typography::section_title("添加 Tox 加密好友")
                                .color(palette.text_primary),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon_button_sized(ui, palette, IconKind::X, 26.0, 13.0, "关闭")
                                .clicked()
                            {
                                state.add_friend_modal_open = false;
                            }
                        });
                    });

                    ui.horizontal(|ui| {
                        ui.label(
                            typography::label_sm("对方 Tox ID (76 位十六进制)")
                                .color(palette.text_secondary),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if compact_pill_btn(
                                ui,
                                palette,
                                "填入示例 ID",
                                palette.surface_hover,
                                palette.primary,
                                Some(palette.border_subtle),
                            )
                            .clicked()
                            {
                                state.add_friend_tox_id = ToxIdentity::generate().tox_id();
                                err_msg.clear();
                            }
                        });
                    });

                    Frame::new()
                        .fill(palette.input)
                        .stroke(if err_msg.is_empty() {
                            palette.stroke_subtle()
                        } else {
                            Stroke::new(1.0, palette.danger)
                        })
                        .corner_radius(radius::sm())
                        .inner_margin(Margin::same(8))
                        .show(ui, |ui| {
                            ui.add(
                                TextEdit::multiline(&mut state.add_friend_tox_id)
                                    .frame(false)
                                    .desired_rows(2)
                                    .desired_width(f32::INFINITY)
                                    .font(typography::font_mono_code())
                                    .text_color(palette.text_primary)
                                    .hint_text(
                                        RichText::new("粘贴 76 位大写十六进制 Tox ID...")
                                            .font(typography::font_mono_code())
                                            .color(palette.text_muted),
                                    ),
                            );
                        });

                    if !err_msg.is_empty() {
                        ui.label(typography::caption(&err_msg).color(palette.danger));
                    }

                    ui.label(typography::label_sm("验证附言").color(palette.text_secondary));
                    Frame::new()
                        .fill(palette.input)
                        .stroke(palette.stroke_subtle())
                        .corner_radius(radius::sm())
                        .inner_margin(Margin::same(8))
                        .show(ui, |ui| {
                            ui.add(
                                TextEdit::singleline(&mut state.add_friend_msg)
                                    .frame(false)
                                    .desired_width(f32::INFINITY)
                                    .font(typography::font_body())
                                    .text_color(palette.text_primary)
                                    .hint_text(
                                        RichText::new("你好，我是林工，请求添加你为好友")
                                            .font(typography::font_body())
                                            .color(palette.text_muted),
                                    ),
                            );
                        });

                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if primary_button(ui, palette, "发送好友请求", Some(IconKind::UserPlus))
                                .clicked()
                            {
                                let msg_text = if state.add_friend_msg.trim().is_empty() {
                                    format!("你好，我是{}，请求添加你为好友。", state.identity.nickname)
                                } else {
                                    state.add_friend_msg.trim().to_owned()
                                };
                                match state
                                    .messenger
                                    .send_friend_request(&state.add_friend_tox_id, &msg_text)
                                {
                                    Ok(()) => {
                                        state.add_friend_tox_id.clear();
                                        state.add_friend_msg.clear();
                                        state.add_friend_modal_open = false;
                                        err_msg.clear();
                                        state.show_toast("已通过 Tox DHT 发送好友请求");
                                    }
                                    Err(_) => {
                                        err_msg =
                                            "Tox ID 校验失败：请输入有效的 76 位十六进制 Tox ID"
                                                .to_owned();
                                    }
                                }
                            }
                            if secondary_button(ui, palette, "取消", None).clicked() {
                                state.add_friend_modal_open = false;
                                err_msg.clear();
                            }
                        });
                    });
                });
        });

    ctx.data_mut(|d| d.insert_temp(err_id, err_msg));
}

fn render_friend_requests_modal(
    ctx: &egui::Context,
    state: &mut AppState,
    palette: &ThemePalette,
    modal_w: f32,
) {
    let mut accept_id: Option<String> = None;
    let mut reject_id: Option<String> = None;

    egui::Area::new(Id::new("keymesh_friend_requests_modal"))
        .order(Order::Foreground)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            Frame::new()
                .fill(palette.surface)
                .stroke(palette.stroke_strong())
                .corner_radius(radius::lg())
                .inner_margin(Margin::same(20))
                .show(ui, |ui| {
                    ui.set_width((modal_w - 40.0).max(240.0));
                    ui.spacing_mut().item_spacing.y = 12.0;

                    ui.horizontal(|ui| {
                        ui.label(
                            typography::section_title(format!(
                                "好友请求 ({})",
                                state.messenger.friend_requests.len()
                            ))
                            .color(palette.text_primary),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon_button_sized(ui, palette, IconKind::X, 26.0, 13.0, "关闭")
                                .clicked()
                            {
                                state.friend_requests_modal_open = false;
                            }
                        });
                    });

                    if state.messenger.friend_requests.is_empty() {
                        ui.add_space(12.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                typography::body("暂无待处理的好友请求")
                                    .color(palette.text_muted),
                            );
                        });
                        ui.add_space(12.0);
                    } else {
                        ScrollArea::vertical()
                            .id_salt("messenger_requests_scroll")
                            .max_height(320.0)
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 10.0;
                                for req in &state.messenger.friend_requests {
                                    Frame::new()
                                        .fill(palette.canvas)
                                        .stroke(palette.stroke_subtle())
                                        .corner_radius(radius::md())
                                        .inner_margin(Margin::same(12))
                                        .show(ui, |ui| {
                                            ui.spacing_mut().item_spacing.y = 8.0;
                                            ui.horizontal(|ui| {
                                                let tone = avatar_tone_for_key(&req.id);
                                                initial_avatar(
                                                    ui,
                                                    palette,
                                                    req.avatar_char,
                                                    palette.avatar_color(tone),
                                                    36.0,
                                                    true,
                                                    None,
                                                );
                                                ui.vertical(|ui| {
                                                    ui.horizontal(|ui| {
                                                        ui.label(
                                                            typography::label(&req.name)
                                                                .color(palette.text_primary),
                                                        );
                                                        ui.with_layout(
                                                            Layout::right_to_left(Align::Center),
                                                            |ui| {
                                                                ui.label(
                                                                    typography::mono_sm(&req.time)
                                                                        .color(palette.text_muted),
                                                                );
                                                            },
                                                        );
                                                    });
                                                    let short_id = if req.tox_id.len() >= 16 {
                                                        format!(
                                                            "{}...{}",
                                                            &req.tox_id[..10],
                                                            &req.tox_id[req.tox_id.len() - 4..]
                                                        )
                                                    } else {
                                                        req.tox_id.clone()
                                                    };
                                                    ui.label(
                                                        typography::mono_sm(short_id)
                                                            .color(palette.text_muted),
                                                    );
                                                });
                                            });

                                            ui.add(
                                                egui::Label::new(
                                                    typography::body(&req.message)
                                                        .color(palette.text_secondary),
                                                )
                                                .wrap(),
                                            );

                                            ui.horizontal(|ui| {
                                                ui.with_layout(
                                                    Layout::right_to_left(Align::Center),
                                                    |ui| {
                                                        if security_button(
                                                            ui,
                                                            palette,
                                                            "同意",
                                                            Some(IconKind::Check),
                                                        )
                                                        .clicked()
                                                        {
                                                            accept_id = Some(req.id.clone());
                                                        }
                                                        if danger_button(
                                                            ui,
                                                            palette,
                                                            "拒绝",
                                                            Some(IconKind::X),
                                                        )
                                                        .clicked()
                                                        {
                                                            reject_id = Some(req.id.clone());
                                                        }
                                                    },
                                                );
                                            });
                                        });
                                }
                            });
                    }
                });
        });

    if let Some(rid) = accept_id {
        if let Ok(new_fid) = state.messenger.accept_friend_request(&rid) {
            let _ = state.messenger.select_friend(&new_fid);
            state.show_toast("已同意好友请求并建立加密会话");
            if state.messenger.friend_requests.is_empty() {
                state.friend_requests_modal_open = false;
            }
        }
    }
    if let Some(rid) = reject_id {
        if state.messenger.reject_friend_request(&rid).is_ok() {
            state.show_toast("已拒绝该好友请求");
            if state.messenger.friend_requests.is_empty() {
                state.friend_requests_modal_open = false;
            }
        }
    }
}

fn render_share_vault_picker_modal(
    ctx: &egui::Context,
    state: &mut AppState,
    palette: &ThemePalette,
    modal_w: f32,
) {
    let query_id = Id::new(ID_VAULT_PICKER_QUERY);
    let mut query = ui_temp_get_string(ctx, query_id);
    let mut chosen_record: Option<VaultRecord> = None;

    let peer_name = state
        .messenger
        .selected_friend()
        .map(|f| f.name.clone())
        .unwrap_or_else(|| "当前好友".to_owned());

    egui::Area::new(Id::new("keymesh_share_vault_picker_modal"))
        .order(Order::Foreground)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            Frame::new()
                .fill(palette.surface)
                .stroke(palette.stroke_strong())
                .corner_radius(radius::lg())
                .inner_margin(Margin::same(20))
                .show(ui, |ui| {
                    ui.set_width((modal_w - 40.0).max(260.0));
                    ui.spacing_mut().item_spacing.y = 10.0;

                    ui.horizontal(|ui| {
                        let (ic_r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                        paint_icon(ui.painter(), ic_r, IconKind::KeyRound, palette.security);
                        ui.label(
                            typography::section_title("分享保险库记录").color(palette.text_primary),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon_button_sized(ui, palette, IconKind::X, 26.0, 13.0, "关闭")
                                .clicked()
                            {
                                state.share_vault_picker_open = false;
                            }
                        });
                    });

                    ui.label(
                        typography::caption(format!(
                            "选择一条凭证通过 Tox E2E 加密卡片发送给「{peer_name}」"
                        ))
                        .color(palette.text_secondary),
                    );

                    search_input(ui, palette, &mut query, "搜索保险库标题、网址或用户名...", None);

                    let q_lower = query.trim().to_lowercase();
                    ScrollArea::vertical()
                        .id_salt("messenger_vault_picker_scroll")
                        .max_height(300.0)
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 6.0;
                            let mut count = 0usize;
                            for rec in &state.vault.records {
                                if !q_lower.is_empty()
                                    && !rec.title.to_lowercase().contains(&q_lower)
                                    && !rec.url.to_lowercase().contains(&q_lower)
                                    && !rec.username.to_lowercase().contains(&q_lower)
                                {
                                    continue;
                                }
                                count += 1;
                                let row = Frame::new()
                                    .fill(palette.canvas)
                                    .stroke(palette.stroke_subtle())
                                    .corner_radius(radius::sm())
                                    .inner_margin(Margin::same(10))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            let tone =
                                                crate::state::badge_tone_to_avatar_tone(rec.badge_tone);
                                            let badge_ch = rec
                                                .badge_char
                                                .chars()
                                                .next()
                                                .unwrap_or('凭');
                                            initial_avatar(
                                                ui,
                                                palette,
                                                badge_ch,
                                                palette.avatar_color(tone),
                                                32.0,
                                                false,
                                                None,
                                            );
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing.y = 1.0;
                                                ui.add(
                                                    egui::Label::new(
                                                        typography::label(&rec.title)
                                                            .color(palette.text_primary),
                                                    )
                                                    .truncate(),
                                                );
                                                ui.add(
                                                    egui::Label::new(
                                                        typography::mono_sm(format!(
                                                            "{} · {}",
                                                            rec.username, rec.url
                                                        ))
                                                        .color(palette.text_secondary),
                                                    )
                                                    .truncate(),
                                                );
                                            });
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if compact_pill_btn(
                                                        ui,
                                                        palette,
                                                        "发送",
                                                        palette.primary,
                                                        palette.on_accent,
                                                        None,
                                                    )
                                                    .clicked()
                                                    {
                                                        chosen_record = Some(rec.clone());
                                                    }
                                                },
                                            );
                                        });
                                    });
                                paint_left_accent(ui.painter(), row.response.rect, palette.security);
                            }

                            if count == 0 {
                                ui.add_space(16.0);
                                ui.vertical_centered(|ui| {
                                    ui.label(
                                        typography::caption("未找到匹配的保险库记录")
                                            .color(palette.text_muted),
                                    );
                                });
                            }
                        });
                });
        });

    ctx.data_mut(|d| d.insert_temp(query_id, query));

    if let Some(rec) = chosen_record {
        if let Some(fid) = state.messenger.selected_friend_id.clone() {
            let payload = SharedCredentialPayload {
                title: rec.title.clone(),
                url: rec.url.clone(),
                username: rec.username.clone(),
                password: rec.password.clone(),
                tags: rec.tags.clone(),
                notes: rec.notes.clone(),
            };
            if state.messenger.share_credential(&fid, payload).is_ok() {
                state.share_vault_picker_open = false;
                state.show_toast(format!("已加密分享「{}」", rec.title));
            }
        }
    }
}

// ───────────────────────── Actions & Helpers ─────────────────────────

fn send_chat_draft(state: &mut AppState, friend_id: &str) {
    let trimmed = state.chat_draft.trim().to_owned();
    if trimmed.is_empty() {
        return;
    }
    if state.messenger.send_text(friend_id, &trimmed).is_ok() {
        state.chat_draft.clear();
    }
}

fn trigger_send_file(state: &mut AppState, friend_id: &str) {
    let (file_name, size_bytes, is_demo) = if state.clipboard.dry_run {
        ("keymesh_demo_bundle.pdf".to_owned(), 6_710_886_u64, true)
    } else if let Some(path) = rfd::FileDialog::new()
        .set_title("选择要通过 P2P 发送的文件")
        .pick_file()
    {
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("attachment.bin")
            .to_owned();
        let size = std::fs::metadata(&path)
            .map(|m| m.len().max(1024))
            .unwrap_or(1_048_576);
        (name, size, false)
    } else {
        ("keymesh_demo_notes.pdf".to_owned(), 4_928_307_u64, true)
    };

    if let Ok(mid) = state.messenger.send_file(friend_id, &file_name, size_bytes) {
        let _ = state.messenger.accept_transfer(friend_id, &mid);
        if is_demo {
            state.show_toast(format!("已发起演示文件 P2P 传输：{}", file_name));
        } else {
            state.show_toast(format!("已开始 P2P 发送文件：{}", file_name));
        }
    }
}

fn start_call_with_friend(state: &mut AppState, friend: &Friend) {
    match state
        .voice
        .start_outgoing(&friend.id, &friend.name, friend.avatar_char)
    {
        Ok(()) => {
            state.show_toast(format!("正在通过 Tox 加密呼叫 {}…", friend.name));
        }
        Err(_) => {
            state.show_toast("当前已有语音通话进行中");
        }
    }
}

fn cycle_status(cur: OnlineStatus) -> OnlineStatus {
    match cur {
        OnlineStatus::Online => OnlineStatus::Away,
        OnlineStatus::Away => OnlineStatus::Busy,
        OnlineStatus::Busy => OnlineStatus::Offline,
        OnlineStatus::Offline => OnlineStatus::Online,
    }
}

fn status_color(palette: &ThemePalette, status: OnlineStatus) -> Color32 {
    match status {
        OnlineStatus::Online => palette.security,
        OnlineStatus::Away => palette.warning,
        OnlineStatus::Busy => palette.danger,
        OnlineStatus::Offline => palette.text_muted,
    }
}

fn friend_avatar_tone(friend: &Friend) -> AvatarTone {
    match friend.id.as_str() {
        "friend-chen" => AvatarTone::Emerald,
        "friend-wang" => AvatarTone::Blue,
        "friend-alex" => AvatarTone::Amber,
        "friend-zhao" => AvatarTone::Slate,
        _ => avatar_tone_for_key(&friend.id),
    }
}

fn paint_friend_avatar(
    painter: &egui::Painter,
    palette: &ThemePalette,
    friend: &Friend,
    rect: Rect,
    status_ring_bg: Option<Color32>,
) {
    let dot = status_ring_bg.map(|ring_bg| (status_color(palette, friend.status), ring_bg));
    if friend.is_own_device {
        painter.rect(
            rect,
            radius::pill(),
            palette.surface_active,
            palette.stroke_strong(),
            StrokeKind::Inside,
        );
        let side = (rect.width() * 0.48).clamp(12.0, 20.0);
        paint_icon(
            painter,
            Rect::from_center_size(rect.center(), Vec2::splat(side)),
            IconKind::Laptop,
            palette.text_primary,
        );
        if let Some((dot_color, ring_bg)) = dot {
            paint_status_dot(painter, rect, dot_color, ring_bg);
        }
    } else if friend.status == OnlineStatus::Offline {
        paint_circle_avatar(
            painter,
            rect,
            friend.avatar_char,
            palette.surface,
            palette.text_secondary,
            Some(palette.border_strong),
            dot,
        );
    } else {
        let tone = friend_avatar_tone(friend);
        paint_circle_avatar(
            painter,
            rect,
            friend.avatar_char,
            palette.avatar_color(tone),
            palette.on_accent,
            None,
            dot,
        );
    }
}

fn paint_circle_avatar(
    painter: &egui::Painter,
    rect: Rect,
    ch: char,
    fill: Color32,
    fg: Color32,
    border: Option<Color32>,
    dot: Option<(Color32, Color32)>,
) {
    let stroke = match border {
        Some(c) => Stroke::new(1.0, c),
        None => Stroke::NONE,
    };
    painter.rect(rect, radius::pill(), fill, stroke, StrokeKind::Inside);

    let mut buf = [0u8; 4];
    let glyph = ch.encode_utf8(&mut buf);
    let font = egui::FontId::new(
        (rect.width() * 0.42).clamp(11.0, 22.0),
        egui::FontFamily::Proportional,
    );
    painter.text(rect.center(), Align2::CENTER_CENTER, glyph, font, fg);

    if let Some((dot_color, ring_bg)) = dot {
        paint_status_dot(painter, rect, dot_color, ring_bg);
    }
}

fn paint_status_dot(painter: &egui::Painter, rect: Rect, dot_color: Color32, ring_bg: Color32) {
    let r = (rect.width() * 0.13).clamp(3.2, 5.0);
    let center = pos2(rect.right() - r * 0.85, rect.bottom() - r * 0.85);
    painter.circle_filled(center, r + 1.8, ring_bg);
    painter.circle_filled(center, r, dot_color);
}

fn compact_pill_btn(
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
    let desired = vec2((g.size().x + 16.0).max(40.0), 22.0);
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
            pos2(rect.center().x - g.size().x * 0.5, rect.center().y - g.size().y * 0.5),
            g,
            fg,
        );
    }
    resp
}

fn full_width_card_button(
    ui: &mut Ui,
    palette: &ThemePalette,
    label: &str,
    width: f32,
    primary: bool,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 28.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let (bg, border, fg) = if primary {
            let b = if resp.hovered() {
                palette.primary_hover
            } else {
                palette.primary
            };
            (b, Stroke::NONE, palette.on_accent)
        } else {
            let b = if resp.hovered() {
                palette.surface_active
            } else if palette.is_dark {
                palette.surface_hover
            } else {
                palette.canvas
            };
            (b, palette.stroke_subtle(), palette.text_primary)
        };
        ui.painter()
            .rect(rect, radius::sm(), bg, border, StrokeKind::Inside);
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            typography::font_label_sm(),
            fg,
        );
    }
    resp
}

fn truncate_to_width(
    painter: &egui::Painter,
    text: &str,
    font: egui::FontId,
    max_width: f32,
) -> String {
    let full = painter.layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE);
    if full.size().x <= max_width {
        return text.to_owned();
    }
    let mut out = String::new();
    for ch in text.chars() {
        out.push(ch);
        let test = format!("{out}…");
        let w = painter
            .layout_no_wrap(test, font.clone(), Color32::WHITE)
            .size()
            .x;
        if w > max_width {
            out.pop();
            break;
        }
    }
    format!("{out}…")
}

fn transfer_status_short(status: &TransferStatus) -> String {
    match status {
        TransferStatus::WaitingAccept => "等待接收".to_owned(),
        TransferStatus::Transferring { progress, .. } => format!("传输中 {:.0}%", progress),
        TransferStatus::Paused { progress } => format!("已暂停 {:.0}%", progress),
        TransferStatus::Completed => "已完成".to_owned(),
        TransferStatus::Cancelled => "已取消".to_owned(),
    }
}

fn derive_friend_fingerprint(friend_id: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in friend_id.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    let h2 = h.rotate_left(23) ^ 0x9E37_79B9_7F4A_7C15;
    format!(
        "{:04X} {:04X} {:04X} {:04X}\n{:04X} {:04X} {:04X} {:04X}",
        (h >> 48) & 0xFFFF,
        (h >> 32) & 0xFFFF,
        (h >> 16) & 0xFFFF,
        h & 0xFFFF,
        (h2 >> 48) & 0xFFFF,
        (h2 >> 32) & 0xFFFF,
        (h2 >> 16) & 0xFFFF,
        h2 & 0xFFFF,
    )
}

fn format_hex_lines(hex: &str, per_line: usize) -> String {
    let mut out = String::with_capacity(hex.len() + 4);
    for (i, ch) in hex.chars().enumerate() {
        if i > 0 && i % per_line == 0 {
            out.push('\n');
        }
        out.push(ch);
    }
    out
}

fn ui_temp_get_string(ctx: &egui::Context, id: Id) -> String {
    ctx.data(|d| d.get_temp::<String>(id)).unwrap_or_default()
}
