//! Vault screens: D1 Desktop 3-pane Master-Detail Vault & M1/M2 Mobile Vault.
//!
//! Faithfully implements the KeyMesh Stitch design prototypes in both Dark and Light themes:
//! - D1 (`keymesh_d1` / `keymesh_light`): Category Sidebar (180px) + Vault List (360px) + Detail/Edit Panel
//! - M1 (`m1` / `light_1`): Mobile Vault list with horizontal filter chips, touch cards, and floating "+" FAB
//! - M2 (`m2` / `light_4`): Mobile Record Detail + interactive Random Password Generator bottom sheet
//! - Modals: Tox E2E credential sharing friend picker & destructive delete confirmation dialog

use egui::{
    Align, Align2, Area, Color32, CornerRadius, Frame, Id, Key, Layout, Margin, Modifiers, Order,
    Rect, RichText, ScrollArea, Sense, Shadow, SidePanel, Stroke, StrokeKind, TextEdit,
    TopBottomPanel, Ui, UiBuilder, Vec2, pos2, vec2,
};
use keymesh_core::{
    BadgeTone, CustomField, StrengthLevel, VaultFilter, VaultRecord, evaluate_strength,
};
use keymesh_net::{OnlineStatus, SharedCredentialPayload};

use crate::icons::{IconKind, icon_button_sized, paint_icon};
use crate::state::{AppState, badge_tone_to_avatar_tone};
use crate::theme::{ThemePalette, radius, spacing, typography};
use crate::widgets::{
    active_row_frame, danger_button, divider, initial_avatar, primary_button, search_input,
    secondary_button, status_pill, toggle_switch,
};

const ALL_BADGE_TONES: [BadgeTone; 5] = [
    BadgeTone::Emerald,
    BadgeTone::Blue,
    BadgeTone::Amber,
    BadgeTone::Slate,
    BadgeTone::Danger,
];

/// Map a core `BadgeTone` to its semantic dot/accent color in the active palette.
fn tone_dot_color(palette: &ThemePalette, tone: BadgeTone) -> Color32 {
    match tone {
        BadgeTone::Emerald => palette.security,
        BadgeTone::Blue => palette.primary,
        BadgeTone::Amber => palette.warning,
        BadgeTone::Danger => palette.danger,
        BadgeTone::Slate => palette.text_secondary,
    }
}

/// Resolve a tag name to a consistent colored dot using `tag_groups` or fallback.
fn tag_dot_color(state: &AppState, palette: &ThemePalette, tag: &str) -> Color32 {
    if let Some(group) = state.vault.tag_groups.iter().find(|g| g.name == tag) {
        tone_dot_color(palette, group.tone)
    } else if tag.contains("生产") || tag.contains("核心") {
        palette.primary
    } else {
        palette.text_secondary
    }
}

/// Resolve the first display character for a record avatar badge.
fn record_badge_char(rec: &VaultRecord) -> char {
    rec.badge_char
        .chars()
        .next()
        .or_else(|| rec.title.trim().chars().next())
        .unwrap_or('K')
}

/// Resolve the semantic color for a password strength level.
fn strength_color(palette: &ThemePalette, level: StrengthLevel) -> Color32 {
    match level {
        StrengthLevel::Weak => palette.danger,
        StrengthLevel::Medium => palette.warning,
        StrengthLevel::Strong => palette.primary,
        StrengthLevel::VeryStrong => palette.security,
    }
}

/// Create a fresh blank record ready for creation in the edit form.
pub(crate) fn new_blank_record() -> VaultRecord {
    VaultRecord {
        id: String::new(),
        title: String::new(),
        badge_char: String::new(),
        badge_tone: BadgeTone::Blue,
        url: "https://".to_owned(),
        username: String::new(),
        password: String::new(),
        tags: Vec::new(),
        favorite: false,
        notes: String::new(),
        custom_fields: Vec::new(),
        updated_at: String::new(),
        last_opened_epoch: 0,
    }
}

/// Paint a crisp 1px vertical hairline divider along the right edge of `rect`.
fn paint_right_border(ui: &Ui, rect: Rect, palette: &ThemePalette) {
    ui.painter().line_segment(
        [
            pos2(rect.right() - 0.5, rect.top()),
            pos2(rect.right() - 0.5, rect.bottom()),
        ],
        palette.stroke_subtle(),
    );
}

/// Paint a crisp 1px horizontal hairline divider along the bottom edge of `rect`.
fn paint_bottom_border(ui: &Ui, rect: Rect, palette: &ThemePalette) {
    ui.painter().line_segment(
        [
            pos2(rect.left(), rect.bottom() - 0.5),
            pos2(rect.right(), rect.bottom() - 0.5),
        ],
        palette.stroke_subtle(),
    );
}

/// Paint a crisp 1px horizontal hairline divider along the top edge of `rect`.
fn paint_top_border(ui: &Ui, rect: Rect, palette: &ThemePalette) {
    ui.painter().line_segment(
        [
            pos2(rect.left(), rect.top() + 0.5),
            pos2(rect.right(), rect.top() + 0.5),
        ],
        palette.stroke_subtle(),
    );
}

// ============================================================================
// Desktop 3-Column Master-Detail Vault Screen (D1)
// ============================================================================

/// Desktop 3-pane Vault screen (D1: Category Sidebar + Vault List + Detail/Edit Panel).
pub fn show_desktop(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    let avail_w = ui.available_width();
    let sidebar_w = if avail_w < 860.0 { 156.0 } else { 180.0 };
    let list_w = if avail_w < 860.0 { 290.0 } else { 360.0 };

    // 1. Category Sidebar (180px wide, palette.sidebar, 1px right border)
    SidePanel::left("vault_category_sidebar")
        .exact_width(sidebar_w)
        .resizable(false)
        .frame(
            Frame::new()
                .fill(palette.sidebar)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::ZERO),
        )
        .show_inside(ui, |ui| {
            let panel_rect = ui.max_rect();
            show_category_sidebar(ui, state, palette);
            paint_right_border(ui, panel_rect, palette);
        });

    // 2. Vault List Column (360px wide, palette.canvas, 1px right border)
    SidePanel::left("vault_list_column")
        .exact_width(list_w)
        .resizable(false)
        .frame(
            Frame::new()
                .fill(palette.canvas)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::ZERO),
        )
        .show_inside(ui, |ui| {
            let panel_rect = ui.max_rect();
            show_desktop_list_column(ui, state, palette);
            paint_right_border(ui, panel_rect, palette);
        });

    // 3. Right Detail / Create-Edit Panel (remaining width, palette.surface)
    egui::CentralPanel::default()
        .frame(
            Frame::new()
                .fill(palette.surface)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::ZERO),
        )
        .show_inside(ui, |ui| {
            if state.editing_record.is_some() {
                show_desktop_edit_panel(ui, state, palette);
            } else {
                show_desktop_detail_panel(ui, state, palette);
            }
        });

    // Transient modals (Tox Share Picker + Delete Confirmation)
    show_vault_modals(ui.ctx(), state, palette);
}

fn show_category_sidebar(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    let total_count = state.vault.count_total();
    let fav_count = state.vault.count_favorites();
    let tag_groups: Vec<(String, BadgeTone)> = state
        .vault
        .tag_groups
        .iter()
        .map(|g| (g.name.clone(), g.tone))
        .collect();

    ScrollArea::vertical()
        .id_salt("vault_sidebar_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Frame::new()
                .inner_margin(Margin::same(spacing::CARD_PADDING as i8))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 4.0);

                    // Section 1: 快速筛选
                    ui.horizontal(|ui| {
                        ui.add_space(6.0);
                        ui.label(
                            typography::label_sm("快速筛选").color(palette.text_secondary),
                        );
                    });
                    ui.add_space(2.0);

                    if sidebar_filter_row(
                        ui,
                        palette,
                        IconKind::Layers,
                        "全部记录",
                        Some(total_count),
                        state.vault_filter == VaultFilter::All,
                    )
                    .clicked()
                    {
                        state.vault_filter = VaultFilter::All;
                    }

                    if sidebar_filter_row(
                        ui,
                        palette,
                        IconKind::Star,
                        "置顶收藏",
                        Some(fav_count),
                        state.vault_filter == VaultFilter::Favorites,
                    )
                    .clicked()
                    {
                        state.vault_filter = VaultFilter::Favorites;
                    }

                    if sidebar_filter_row(
                        ui,
                        palette,
                        IconKind::Clock,
                        "最近打开",
                        None,
                        state.vault_filter == VaultFilter::Recent,
                    )
                    .clicked()
                    {
                        state.vault_filter = VaultFilter::Recent;
                    }

                    ui.add_space(18.0);

                    // Section 2: 标签分组
                    ui.horizontal(|ui| {
                        ui.add_space(6.0);
                        ui.label(
                            typography::label_sm("标签分组").color(palette.text_secondary),
                        );
                    });
                    ui.add_space(2.0);

                    for (name, tone) in tag_groups {
                        let active = matches!(&state.vault_filter, VaultFilter::Tag(t) if t == &name);
                        let dot_color = tone_dot_color(palette, tone);
                        if sidebar_tag_row(ui, palette, dot_color, &name, active).clicked() {
                            state.vault_filter = VaultFilter::Tag(name);
                        }
                    }
                });
        });
}

fn sidebar_filter_row(
    ui: &mut Ui,
    palette: &ThemePalette,
    icon: IconKind,
    label: &str,
    count: Option<usize>,
    active: bool,
) -> egui::Response {
    let w = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let (bg, border) = if active {
            if palette.is_dark {
                (palette.surface_active, Stroke::NONE)
            } else {
                (palette.surface, palette.stroke_subtle())
            }
        } else if response.hovered() {
            (palette.surface_hover, Stroke::NONE)
        } else {
            (Color32::TRANSPARENT, Stroke::NONE)
        };
        painter.rect(rect, radius::sm(), bg, border, StrokeKind::Inside);

        let icon_color = if active {
            palette.primary
        } else if response.hovered() {
            palette.text_primary
        } else {
            palette.text_secondary
        };
        let text_color = if active || response.hovered() {
            palette.text_primary
        } else {
            palette.text_secondary
        };

        let cy = rect.center().y;
        let icon_rect = Rect::from_center_size(pos2(rect.left() + 17.0, cy), Vec2::splat(14.0));
        paint_icon(painter, icon_rect, icon, icon_color);

        painter.text(
            pos2(rect.left() + 32.0, cy),
            Align2::LEFT_CENTER,
            label,
            typography::font_label(),
            text_color,
        );

        if let Some(n) = count {
            painter.text(
                pos2(rect.right() - 10.0, cy),
                Align2::RIGHT_CENTER,
                n.to_string(),
                typography::font_mono_sm(),
                palette.text_secondary,
            );
        }
    }

    response
}

fn sidebar_tag_row(
    ui: &mut Ui,
    palette: &ThemePalette,
    dot_color: Color32,
    label: &str,
    active: bool,
) -> egui::Response {
    let w = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(w, 29.0), Sense::click());

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let (bg, border) = if active {
            if palette.is_dark {
                (palette.surface_active, Stroke::NONE)
            } else {
                (palette.surface, palette.stroke_subtle())
            }
        } else if response.hovered() {
            (palette.surface_hover, Stroke::NONE)
        } else {
            (Color32::TRANSPARENT, Stroke::NONE)
        };
        painter.rect(rect, radius::sm(), bg, border, StrokeKind::Inside);

        let cy = rect.center().y;
        painter.circle_filled(pos2(rect.left() + 14.0, cy), 4.0, dot_color);

        let text_color = if active || response.hovered() {
            palette.text_primary
        } else {
            palette.text_secondary
        };
        painter.text(
            pos2(rect.left() + 28.0, cy),
            Align2::LEFT_CENTER,
            label,
            typography::font_body(),
            text_color,
        );
    }

    response
}

fn show_desktop_list_column(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    // Top Header: search_input + "+ 新建" primary button
    TopBottomPanel::top("vault_list_header")
        .exact_height(56.0)
        .frame(
            Frame::new()
                .fill(palette.canvas)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::symmetric(12, 12)),
        )
        .show_inside(ui, |ui| {
            let hdr_rect = ui.max_rect().expand2(vec2(12.0, 12.0));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let btn_w = 78.0;
                let search_w = (ui.available_width() - btn_w - 8.0).max(120.0);

                ui.allocate_ui_with_layout(
                    vec2(search_w, 32.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.set_width(search_w);
                        search_input(
                            ui,
                            palette,
                            &mut state.vault_search,
                            "搜索名称、链接、账号、标签...",
                            Some("Ctrl+K"),
                        );
                    },
                );

                if primary_button(ui, palette, "新建", Some(IconKind::Plus)).clicked() {
                    state.editing_record = Some(new_blank_record());
                    state.creating_new_record = true;
                    state.detail_show_password = false;
                }
            });
            paint_bottom_border(ui, hdr_rect, palette);
        });

    // Scrollable filtered record list
    let records: Vec<VaultRecord> = state
        .vault
        .search(&state.vault_filter, &state.vault_search)
        .into_iter()
        .cloned()
        .collect();

    egui::CentralPanel::default()
        .frame(
            Frame::new()
                .fill(palette.canvas)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::ZERO),
        )
        .show_inside(ui, |ui| {
            if records.is_empty() {
                show_empty_vault_list(ui, state, palette);
                return;
            }

            ScrollArea::vertical()
                .id_salt("vault_list_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    Frame::new()
                        .inner_margin(Margin::same(spacing::COMPACT_GAP as i8))
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing = vec2(0.0, 4.0);
                            for rec in &records {
                                let is_selected =
                                    state.selected_record_id.as_deref() == Some(rec.id.as_str());
                                show_desktop_vault_row(ui, state, palette, rec, is_selected);
                            }
                        });
                });
        });
}

fn show_empty_vault_list(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    ui.centered_and_justified(|ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(40.0);
            let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
            ui.painter().rect(
                icon_rect,
                radius::md(),
                palette.surface,
                palette.stroke_subtle(),
                StrokeKind::Inside,
            );
            paint_icon(
                ui.painter(),
                Rect::from_center_size(icon_rect.center(), Vec2::splat(18.0)),
                IconKind::Search,
                palette.text_muted,
            );
            ui.add_space(10.0);
            ui.label(typography::label("未找到匹配的凭证记录").color(palette.text_primary));
            ui.add_space(4.0);
            ui.label(
                typography::caption("尝试修改搜索关键词或切换左侧筛选分类")
                    .color(palette.text_secondary),
            );
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if !state.vault_search.is_empty() || state.vault_filter != VaultFilter::All {
                    if secondary_button(ui, palette, "重置筛选", None).clicked() {
                        state.vault_search.clear();
                        state.vault_filter = VaultFilter::All;
                    }
                }
                if primary_button(ui, palette, "新建记录", Some(IconKind::Plus)).clicked() {
                    state.editing_record = Some(new_blank_record());
                    state.creating_new_record = true;
                }
            });
        });
    });
}

fn show_desktop_vault_row(
    ui: &mut Ui,
    state: &mut AppState,
    palette: &ThemePalette,
    rec: &VaultRecord,
    is_selected: bool,
) {
    let mut open_clicked = false;
    let mut copy_user_clicked = false;
    let mut copy_pass_clicked = false;
    let mut row_body_clicked = false;

    let hover_id = ui.make_persistent_id(("vault_row_hover", &rec.id));
    let was_hovered = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(hover_id).unwrap_or(false));
    let show_actions = is_selected || was_hovered;

    let inner = active_row_frame(ui, palette, is_selected, |ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height(40.0);
        let row_w = ui.available_width();
        let actions_w = if show_actions { 84.0 } else { 0.0 };
        let left_w = (row_w - actions_w - if show_actions { 6.0 } else { 0.0 }).max(120.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;

            // Left clickable area: avatar + title/star + monospace url · username
            let left_resp = ui
                .allocate_ui_with_layout(
                    vec2(left_w, 38.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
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

                        let text_w = (ui.available_width() - 4.0).max(60.0);
                        ui.allocate_ui_with_layout(
                            vec2(text_w, 38.0),
                            Layout::top_down(Align::LEFT),
                            |ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;

                                // Title + gold star
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    let title_max_w = if rec.favorite {
                                        (text_w - 18.0).max(40.0)
                                    } else {
                                        text_w
                                    };
                                    ui.scope(|ui| {
                                        ui.set_max_width(title_max_w);
                                        ui.add(
                                            egui::Label::new(
                                                typography::label(&rec.title)
                                                    .color(palette.text_primary),
                                            )
                                            .truncate(),
                                        );
                                    });
                                    if rec.favorite {
                                        let (star_rect, _) = ui.allocate_exact_size(
                                            Vec2::splat(12.0),
                                            Sense::hover(),
                                        );
                                        paint_icon(
                                            ui.painter(),
                                            star_rect,
                                            IconKind::StarFilled,
                                            palette.warning,
                                        );
                                    }
                                });

                                // Monospace url_summary · username
                                let subtitle = format!("{} · {}", rec.url_summary(), rec.username);
                                ui.add(
                                    egui::Label::new(
                                        typography::mono_sm(subtitle)
                                            .color(palette.text_secondary),
                                    )
                                    .truncate(),
                                );
                            },
                        );
                    },
                )
                .response;

            if left_resp.interact(Sense::click()).clicked() {
                row_body_clicked = true;
            }

            // Right inline action buttons (visible on active or hovered row)
            if show_actions {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    if icon_button_sized(ui, palette, IconKind::KeyRound, 25.0, 13.0, "复制密码")
                        .clicked()
                    {
                        copy_pass_clicked = true;
                    }
                    if icon_button_sized(ui, palette, IconKind::User, 25.0, 13.0, "复制账号")
                        .clicked()
                    {
                        copy_user_clicked = true;
                    }
                    if icon_button_sized(
                        ui,
                        palette,
                        IconKind::ExternalLink,
                        25.0,
                        13.0,
                        "打开链接",
                    )
                    .clicked()
                    {
                        open_clicked = true;
                    }
                });
            }
        });
    });

    let row_rect = inner.response.rect;
    let hovered_now = ui.rect_contains_pointer(row_rect);
    ui.ctx().data_mut(|d| d.insert_temp(hover_id, hovered_now));

    let bg_clicked = inner.response.interact(Sense::click()).clicked();

    if open_clicked {
        state.vault.mark_opened(&rec.id);
        state.open_url(&rec.url);
    } else if copy_user_clicked {
        state.copy_plain(&rec.username, "账号");
    } else if copy_pass_clicked {
        state.copy_secret_with_autoclear(&rec.password, "已复制密码");
    } else if row_body_clicked || bg_clicked {
        state.selected_record_id = Some(rec.id.clone());
        state.editing_record = None;
        state.creating_new_record = false;
        state.detail_show_password = false;
    }
}

// ============================================================================
// Desktop Right Detail Panel (Read-Only View)
// ============================================================================

fn show_desktop_detail_panel(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    let Some(rec) = state.selected_record().cloned() else {
        ui.centered_and_justified(|ui| {
            ui.vertical_centered(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                ui.painter().rect(
                    r,
                    radius::md(),
                    palette.canvas,
                    palette.stroke_subtle(),
                    StrokeKind::Inside,
                );
                paint_icon(
                    ui.painter(),
                    Rect::from_center_size(r.center(), Vec2::splat(22.0)),
                    IconKind::KeyRound,
                    palette.text_muted,
                );
                ui.add_space(12.0);
                ui.label(
                    typography::section_title("未选择凭证记录").color(palette.text_primary),
                );
                ui.add_space(4.0);
                ui.label(
                    typography::body("从左侧列表选择一条记录，或点击下方按钮创建新凭证")
                        .color(palette.text_secondary),
                );
                ui.add_space(14.0);
                if primary_button(ui, palette, "新建凭证记录", Some(IconKind::Plus)).clicked() {
                    state.editing_record = Some(new_blank_record());
                    state.creating_new_record = true;
                }
            });
        });
        return;
    };

    // Pinned Bottom Metadata Footer
    TopBottomPanel::bottom("vault_detail_footer")
        .exact_height(46.0)
        .frame(
            Frame::new()
                .fill(palette.surface)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::symmetric(24, 12)),
        )
        .show_inside(ui, |ui| {
            let frect = ui.max_rect().expand2(vec2(24.0, 12.0));
            paint_top_border(ui, frect, palette);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let (shield_rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                paint_icon(
                    ui.painter(),
                    shield_rect,
                    IconKind::ShieldCheck,
                    palette.security,
                );
                let updated = if rec.updated_at.is_empty() {
                    "刚刚"
                } else {
                    rec.updated_at.as_str()
                };
                ui.label(
                    typography::caption(format!("本地 AES-256-GCM 加密 · 更新于 {updated}"))
                        .color(palette.text_secondary),
                );
            });
        });

    // Main Detail Content
    egui::CentralPanel::default()
        .frame(
            Frame::new()
                .fill(palette.surface)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::ZERO),
        )
        .show_inside(ui, |ui| {
            ScrollArea::vertical()
                .id_salt("vault_detail_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    Frame::new()
                        .inner_margin(Margin::same(spacing::SECTION_GAP as i8))
                        .show(ui, |ui| {
                            let content_w = ui.available_width().min(680.0);
                            ui.set_max_width(content_w);
                            ui.spacing_mut().item_spacing = vec2(8.0, 16.0);

                            // 1. Detail Header
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 12.0;

                                let avatar_bg = palette
                                    .avatar_color(badge_tone_to_avatar_tone(rec.badge_tone));
                                initial_avatar(
                                    ui,
                                    palette,
                                    record_badge_char(&rec),
                                    avatar_bg,
                                    40.0,
                                    false,
                                    None,
                                );

                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    ui.label(
                                        typography::page_title(&rec.title)
                                            .color(palette.text_primary),
                                    );
                                    let (star_rect, star_resp) =
                                        ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                                    if star_resp.hovered() {
                                        ui.painter().rect_filled(
                                            star_rect,
                                            radius::sm(),
                                            palette.surface_hover,
                                        );
                                    }
                                    paint_icon(
                                        ui.painter(),
                                        Rect::from_center_size(
                                            star_rect.center(),
                                            Vec2::splat(16.0),
                                        ),
                                        if rec.favorite {
                                            IconKind::StarFilled
                                        } else {
                                            IconKind::Star
                                        },
                                        if rec.favorite {
                                            palette.warning
                                        } else {
                                            palette.text_muted
                                        },
                                    );
                                    if star_resp
                                        .on_hover_text(if rec.favorite {
                                            "取消置顶收藏"
                                        } else {
                                            "置顶收藏"
                                        })
                                        .clicked()
                                    {
                                        if let Some(fav) = state.vault.toggle_favorite(&rec.id) {
                                            let _ = state.save_vault_to_disk();
                                            state.show_toast(if fav {
                                                "已加入置顶收藏"
                                            } else {
                                                "已取消置顶收藏"
                                            });
                                        }
                                    }
                                });

                                // Top-right action buttons: 通过 Tox 分享 | 编辑 | 删除
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.spacing_mut().item_spacing.x = 8.0;
                                    if danger_button(ui, palette, "删除", None).clicked() {
                                        state.delete_confirm_record_id = Some(rec.id.clone());
                                    }
                                    if secondary_button(ui, palette, "编辑", None).clicked() {
                                        state.editing_record = Some(rec.clone());
                                        state.creating_new_record = false;
                                    }
                                    if tox_share_button(ui, palette, "通过 Tox 分享").clicked() {
                                        state.share_credential_modal = Some(rec.clone());
                                    }
                                });
                            });

                            divider(ui, palette);

                            // 2. Prominent Blue CTA Bar ("一键打开链接" + full monospace URL)
                            let cta_bg = if palette.is_dark {
                                palette.input
                            } else {
                                palette.canvas
                            };
                            Frame::new()
                                .fill(cta_bg)
                                .stroke(palette.stroke_subtle())
                                .corner_radius(radius::md())
                                .inner_margin(Margin::symmetric(14, 12))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let btn_space = 136.0;
                                        let url_max_w = (ui.available_width() - btn_space).max(120.0);
                                        ui.allocate_ui_with_layout(
                                            vec2(url_max_w, 32.0),
                                            Layout::left_to_right(Align::Center),
                                            |ui| {
                                                ui.spacing_mut().item_spacing.x = 8.0;
                                                let (globe_rect, _) = ui.allocate_exact_size(
                                                    Vec2::splat(15.0),
                                                    Sense::hover(),
                                                );
                                                paint_icon(
                                                    ui.painter(),
                                                    globe_rect,
                                                    IconKind::ExternalLink,
                                                    palette.text_secondary,
                                                );
                                                let url_display = if rec.url.is_empty() {
                                                    "未设置链接"
                                                } else {
                                                    rec.url.as_str()
                                                };
                                                let url_resp = ui.add(
                                                    egui::Label::new(
                                                        typography::mono_code(url_display)
                                                            .color(palette.text_primary),
                                                    )
                                                    .truncate()
                                                    .sense(Sense::click()),
                                                );
                                                if url_resp
                                                    .on_hover_text("点击复制链接")
                                                    .clicked()
                                                    && !rec.url.is_empty()
                                                {
                                                    state.copy_plain(&rec.url, "链接");
                                                }
                                            },
                                        );

                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if primary_button(
                                                ui,
                                                palette,
                                                "一键打开链接",
                                                Some(IconKind::ExternalLink),
                                            )
                                            .clicked()
                                            {
                                                state.vault.mark_opened(&rec.id);
                                                state.open_url(&rec.url);
                                            }
                                        });
                                    });
                                });

                            // 3. Structured 1px-Bordered Key-Value Fields Card
                            Frame::new()
                                .fill(palette.canvas)
                                .stroke(palette.stroke_subtle())
                                .corner_radius(radius::md())
                                .inner_margin(Margin::ZERO)
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing = Vec2::ZERO;

                                    // Row: 账号
                                    detail_kv_container(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 12.0;
                                            ui.allocate_ui(vec2(72.0, 24.0), |ui| {
                                                ui.set_min_width(72.0);
                                                ui.label(
                                                    typography::label_sm("账号")
                                                        .color(palette.text_secondary),
                                                );
                                            });
                                            ui.label(
                                                typography::mono_code(&rec.username)
                                                    .color(palette.text_primary),
                                            );
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if compact_surface_button(ui, palette, "复制")
                                                        .clicked()
                                                    {
                                                        state.copy_plain(&rec.username, "账号");
                                                    }
                                                },
                                            );
                                        });
                                    });

                                    divider(ui, palette);

                                    // Row: 密码
                                    detail_kv_container(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 12.0;
                                            ui.allocate_ui(vec2(72.0, 24.0), |ui| {
                                                ui.set_min_width(72.0);
                                                ui.label(
                                                    typography::label_sm("密码")
                                                        .color(palette.text_secondary),
                                                );
                                            });
                                            let pw_text = if state.detail_show_password {
                                                rec.password.clone()
                                            } else {
                                                "••••••••••••••••".to_owned()
                                            };
                                            ui.label(
                                                typography::mono_code(pw_text)
                                                    .color(palette.text_primary),
                                            );
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    ui.spacing_mut().item_spacing.x = 6.0;
                                                    if compact_surface_button(ui, palette, "复制")
                                                        .clicked()
                                                    {
                                                        state.copy_secret_with_autoclear(
                                                            &rec.password,
                                                            "已复制密码",
                                                        );
                                                    }
                                                    let eye_icon = if state.detail_show_password {
                                                        IconKind::EyeOff
                                                    } else {
                                                        IconKind::Eye
                                                    };
                                                    let eye_tip = if state.detail_show_password {
                                                        "隐藏密码"
                                                    } else {
                                                        "显示密码"
                                                    };
                                                    if icon_button_sized(
                                                        ui, palette, eye_icon, 26.0, 14.0, eye_tip,
                                                    )
                                                    .clicked()
                                                    {
                                                        state.detail_show_password =
                                                            !state.detail_show_password;
                                                    }
                                                },
                                            );
                                        });
                                    });

                                    divider(ui, palette);

                                    // Row: 标签
                                    detail_kv_container(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 12.0;
                                            ui.allocate_ui(vec2(72.0, 24.0), |ui| {
                                                ui.set_min_width(72.0);
                                                ui.label(
                                                    typography::label_sm("标签")
                                                        .color(palette.text_secondary),
                                                );
                                            });
                                            if rec.tags.is_empty() {
                                                ui.label(
                                                    typography::caption("未添加标签")
                                                        .color(palette.text_muted),
                                                );
                                            } else {
                                                ui.horizontal_wrapped(|ui| {
                                                    ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                                    for tag in &rec.tags {
                                                        let dot =
                                                            tag_dot_color(state, palette, tag);
                                                        tag_pill(ui, palette, dot, tag);
                                                    }
                                                });
                                            }
                                        });
                                    });

                                    divider(ui, palette);

                                    // Row: 扩展字段
                                    detail_kv_container(ui, |ui| {
                                        ui.horizontal_top(|ui| {
                                            ui.spacing_mut().item_spacing.x = 12.0;
                                            ui.allocate_ui(vec2(72.0, 22.0), |ui| {
                                                ui.set_min_width(72.0);
                                                ui.add_space(2.0);
                                                ui.label(
                                                    typography::label_sm("扩展字段")
                                                        .color(palette.text_secondary),
                                                );
                                            });
                                            if rec.custom_fields.is_empty() {
                                                ui.label(
                                                    typography::caption("无扩展字段")
                                                        .color(palette.text_muted),
                                                );
                                            } else {
                                                ui.horizontal_wrapped(|ui| {
                                                    ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                                    for cf in &rec.custom_fields {
                                                        let text =
                                                            format!("{}: {}", cf.key, cf.value);
                                                        if kv_chip(ui, palette, &text)
                                                            .on_hover_text("点击复制字段值")
                                                            .clicked()
                                                        {
                                                            state.copy_plain(&cf.value, &cf.key);
                                                        }
                                                    }
                                                });
                                            }
                                        });
                                    });

                                    divider(ui, palette);

                                    // Row: 备注
                                    detail_kv_container(ui, |ui| {
                                        ui.horizontal_top(|ui| {
                                            ui.spacing_mut().item_spacing.x = 12.0;
                                            ui.allocate_ui(vec2(72.0, 22.0), |ui| {
                                                ui.set_min_width(72.0);
                                                ui.label(
                                                    typography::label_sm("备注")
                                                        .color(palette.text_secondary),
                                                );
                                            });
                                            let notes = if rec.notes.trim().is_empty() {
                                                "暂无备注"
                                            } else {
                                                rec.notes.as_str()
                                            };
                                            let note_color = if rec.notes.trim().is_empty() {
                                                palette.text_muted
                                            } else {
                                                palette.text_primary
                                            };
                                            ui.add(
                                                egui::Label::new(
                                                    typography::body(notes).color(note_color),
                                                )
                                                .wrap(),
                                            );
                                        });
                                    });
                                });
                        });
                });
        });
}

fn detail_kv_container(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    Frame::new()
        .inner_margin(Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
}

fn tox_share_button(ui: &mut Ui, palette: &ThemePalette, label: &str) -> egui::Response {
    let font = typography::font_label_sm();
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, palette.text_primary);
    let content_w = 13.0 + 6.0 + galley.size().x;
    let desired = vec2(content_w + 22.0, 32.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

    if ui.is_rect_visible(rect) {
        let bg = if response.is_pointer_button_down_on() {
            palette.surface_active
        } else if response.hovered() {
            palette.surface_active
        } else {
            palette.surface_hover
        };
        let painter = ui.painter();
        painter.rect(
            rect,
            radius::sm(),
            bg,
            palette.stroke_strong(),
            StrokeKind::Inside,
        );
        let start_x = rect.center().x - content_w * 0.5;
        let cy = rect.center().y;
        paint_icon(
            painter,
            Rect::from_center_size(pos2(start_x + 6.5, cy), Vec2::splat(13.0)),
            IconKind::Send,
            palette.security,
        );
        painter.galley(
            pos2(start_x + 19.0, cy - galley.size().y * 0.5),
            galley,
            palette.text_primary,
        );
    }

    response
}

fn compact_surface_button(ui: &mut Ui, palette: &ThemePalette, label: &str) -> egui::Response {
    let font = typography::font_label_sm();
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, palette.text_primary);
    let desired = vec2((galley.size().x + 20.0).max(46.0), 26.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

    if ui.is_rect_visible(rect) {
        let bg = if response.is_pointer_button_down_on() {
            palette.surface_active
        } else if response.hovered() {
            palette.surface_hover
        } else {
            palette.surface
        };
        let border = if response.hovered() || !palette.is_dark {
            palette.stroke_strong()
        } else {
            palette.stroke_subtle()
        };
        let painter = ui.painter();
        painter.rect(rect, radius::sm(), bg, border, StrokeKind::Inside);
        painter.galley(
            pos2(
                rect.center().x - galley.size().x * 0.5,
                rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            palette.text_primary,
        );
    }

    response
}

fn tag_pill(ui: &mut Ui, palette: &ThemePalette, dot_color: Color32, text: &str) {
    let font = typography::font_label_sm();
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, palette.text_primary);
    let desired = vec2(10.0 + 6.0 + 6.0 + galley.size().x + 10.0, 22.0);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.rect(
            rect,
            radius::pill(),
            palette.surface,
            palette.stroke_strong(),
            StrokeKind::Inside,
        );
        let cy = rect.center().y;
        painter.circle_filled(pos2(rect.left() + 11.0, cy), 3.0, dot_color);
        painter.galley(
            pos2(rect.left() + 20.0, cy - galley.size().y * 0.5),
            galley,
            palette.text_primary,
        );
    }
}

fn kv_chip(ui: &mut Ui, palette: &ThemePalette, text: &str) -> egui::Response {
    let font = typography::font_mono_sm();
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, palette.text_primary);
    let desired = vec2(galley.size().x + 18.0, 24.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
    if ui.is_rect_visible(rect) {
        let bg = if response.hovered() {
            palette.surface_hover
        } else {
            palette.surface
        };
        let painter = ui.painter();
        painter.rect(
            rect,
            radius::sm(),
            bg,
            palette.stroke_subtle(),
            StrokeKind::Inside,
        );
        painter.galley(
            pos2(
                rect.center().x - galley.size().x * 0.5,
                rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            palette.text_primary,
        );
    }
    response
}

// ============================================================================
// Desktop & Mobile Create / Edit Form
// ============================================================================

fn show_desktop_edit_panel(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    ScrollArea::vertical()
        .id_salt("vault_edit_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Frame::new()
                .inner_margin(Margin::same(spacing::SECTION_GAP as i8))
                .show(ui, |ui| {
                    let content_w = ui.available_width().min(660.0);
                    ui.set_max_width(content_w);
                    show_edit_form_body(ui, state, palette, false);
                });
        });
}

fn show_edit_form_body(
    ui: &mut Ui,
    state: &mut AppState,
    palette: &ThemePalette,
    compact_mobile: bool,
) {
    let Some(mut draft) = state.editing_record.clone() else {
        return;
    };

    let pwgen_open_id = Id::new("vault_edit_pwgen_open");
    let custom_tag_id = Id::new("vault_edit_custom_tag");
    let mut pwgen_open = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(pwgen_open_id).unwrap_or(false));
    let mut custom_tag_draft = ui
        .ctx()
        .data(|d| d.get_temp::<String>(custom_tag_id).unwrap_or_default());

    let mut save_clicked = false;
    let mut cancel_clicked = false;

    ui.spacing_mut().item_spacing = vec2(8.0, 12.0);

    // Header
    ui.horizontal(|ui| {
        let heading = if state.creating_new_record {
            "新建凭证记录"
        } else {
            "编辑凭证记录"
        };
        ui.label(typography::page_title(heading).color(palette.text_primary));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if primary_button(ui, palette, "保存", Some(IconKind::Check)).clicked() {
                save_clicked = true;
            }
            if secondary_button(ui, palette, "取消", None).clicked() {
                cancel_clicked = true;
            }
        });
    });

    divider(ui, palette);

    // Main Form Card
    let card_bg = if compact_mobile {
        palette.surface
    } else {
        palette.canvas
    };

    Frame::new()
        .fill(card_bg)
        .stroke(palette.stroke_subtle())
        .corner_radius(radius::md())
        .inner_margin(Margin::same(spacing::PANEL_PADDING as i8))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 10.0);

            // Title + Badge Tone + Favorite
            form_field_label(ui, palette, "记录名称 *");
            framed_text_input(
                ui,
                palette,
                &mut draft.title,
                "例如：生产环境阿里云控制台",
                false,
                false,
            );

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(10.0, 6.0);
                ui.label(typography::label_sm("徽章颜色").color(palette.text_secondary));
                for tone in ALL_BADGE_TONES {
                    let color = palette.avatar_color(badge_tone_to_avatar_tone(tone));
                    let selected = draft.badge_tone == tone;
                    let (r, resp) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                    if ui.is_rect_visible(r) {
                        ui.painter().circle_filled(r.center(), 7.0, color);
                        if selected {
                            ui.painter().circle_stroke(
                                r.center(),
                                9.5,
                                Stroke::new(1.5, palette.text_primary),
                            );
                        }
                    }
                    if resp.clicked() {
                        draft.badge_tone = tone;
                    }
                }
                ui.add_space(12.0);
                ui.label(typography::label_sm("置顶收藏").color(palette.text_secondary));
                toggle_switch(ui, palette, &mut draft.favorite);
            });

            // URL
            form_field_label(ui, palette, "访问链接 (URL)");
            framed_text_input(
                ui,
                palette,
                &mut draft.url,
                "https://example.com",
                true,
                false,
            );

            // Username
            form_field_label(ui, palette, "登录账号");
            framed_text_input(
                ui,
                palette,
                &mut draft.username,
                "用户名 / 邮箱 / 手机号",
                true,
                false,
            );

            // Password + Show/Hide + Random Password Generator toggle
            ui.horizontal(|ui| {
                form_field_label(ui, palette, "登录密码");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let toggle_lbl = if pwgen_open {
                        "收起密码生成器"
                    } else {
                        "随机密码生成器"
                    };
                    if compact_surface_button(ui, palette, toggle_lbl).clicked() {
                        pwgen_open = !pwgen_open;
                    }
                });
            });

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let input_w = (ui.available_width() - 36.0).max(120.0);
                ui.allocate_ui(vec2(input_w, 32.0), |ui| {
                    framed_text_input(
                        ui,
                        palette,
                        &mut draft.password,
                        "输入密码或使用随机生成器",
                        true,
                        !state.detail_show_password,
                    );
                });
                let eye_icon = if state.detail_show_password {
                    IconKind::EyeOff
                } else {
                    IconKind::Eye
                };
                if icon_button_sized(ui, palette, eye_icon, 32.0, 15.0, "显示/隐藏密码").clicked() {
                    state.detail_show_password = !state.detail_show_password;
                }
            });

            // Inline Password Generator Drawer
            if pwgen_open {
                Frame::new()
                    .fill(palette.sidebar)
                    .stroke(palette.stroke_strong())
                    .corner_radius(radius::md())
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        if show_password_generator_controls(ui, state, palette, "填入此密码") {
                            draft.password = state.pwgen_preview.clone();
                            state.show_toast("已将生成的密码填入表单");
                        }
                    });
            }

            // Tags toggle chips + custom tag input
            form_field_label(ui, palette, "标签分组");
            let tag_names: Vec<(String, BadgeTone)> = state
                .vault
                .tag_groups
                .iter()
                .map(|g| (g.name.clone(), g.tone))
                .collect();

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for (name, tone) in &tag_names {
                    let has_tag = draft.tags.iter().any(|t| t == name);
                    let dot = tone_dot_color(palette, *tone);
                    if selectable_tag_chip(ui, palette, dot, name, has_tag).clicked() {
                        if has_tag {
                            draft.tags.retain(|t| t != name);
                        } else {
                            draft.tags.push(name.clone());
                        }
                    }
                }
                // Extra custom tags not in tag_groups
                let extra: Vec<String> = draft
                    .tags
                    .iter()
                    .filter(|t| !tag_names.iter().any(|(gn, _)| gn == *t))
                    .cloned()
                    .collect();
                for t in extra {
                    if selectable_tag_chip(ui, palette, palette.primary, &format!("{t} ×"), true)
                        .clicked()
                    {
                        draft.tags.retain(|x| x != &t);
                    }
                }
            });

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let w = (ui.available_width() - 82.0).max(120.0);
                ui.allocate_ui(vec2(w, 30.0), |ui| {
                    framed_text_input(
                        ui,
                        palette,
                        &mut custom_tag_draft,
                        "添加自定义标签（如：生产环境）",
                        false,
                        false,
                    );
                });
                if secondary_button(ui, palette, "添加", Some(IconKind::Plus)).clicked() {
                    for part in custom_tag_draft.split([',', '，', ';']) {
                        let t = part.trim();
                        if !t.is_empty() && !draft.tags.iter().any(|x| x == t) {
                            draft.tags.push(t.to_owned());
                        }
                    }
                    custom_tag_draft.clear();
                }
            });

            // Custom Fields
            ui.horizontal(|ui| {
                form_field_label(ui, palette, "扩展字段");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if compact_surface_button(ui, palette, "+ 添加字段").clicked() {
                        draft.custom_fields.push(CustomField::new("", ""));
                    }
                });
            });

            let mut remove_cf: Option<usize> = None;
            for (idx, cf) in draft.custom_fields.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let total_w = (ui.available_width() - 34.0).max(140.0);
                    let key_w = (total_w * 0.38).max(70.0);
                    let val_w = (total_w - key_w - 6.0).max(80.0);
                    ui.push_id(("cf_row", idx), |ui| {
                        ui.allocate_ui(vec2(key_w, 30.0), |ui| {
                            framed_text_input(ui, palette, &mut cf.key, "字段名", false, false);
                        });
                        ui.allocate_ui(vec2(val_w, 30.0), |ui| {
                            framed_text_input(ui, palette, &mut cf.value, "字段值", true, false);
                        });
                    });
                    if icon_button_sized(ui, palette, IconKind::Trash, 28.0, 13.0, "删除字段")
                        .clicked()
                    {
                        remove_cf = Some(idx);
                    }
                });
            }
            if let Some(idx) = remove_cf {
                draft.custom_fields.remove(idx);
            }

            // Notes
            form_field_label(ui, palette, "备注");
            Frame::new()
                .fill(palette.input)
                .stroke(palette.stroke_subtle())
                .corner_radius(radius::sm())
                .inner_margin(Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.add(
                        TextEdit::multiline(&mut draft.notes)
                            .frame(false)
                            .desired_rows(3)
                            .desired_width(f32::INFINITY)
                            .font(typography::font_body())
                            .text_color(palette.text_primary)
                            .hint_text(
                                RichText::new("添加 VPN 要求、轮换周期或其他说明...")
                                    .font(typography::font_body())
                                    .color(palette.text_muted),
                            ),
                    );
                });
        });

    ui.ctx().data_mut(|d| {
        d.insert_temp(pwgen_open_id, pwgen_open);
        d.insert_temp(custom_tag_id, custom_tag_draft);
    });

    if cancel_clicked {
        state.editing_record = None;
        state.creating_new_record = false;
        if compact_mobile && state.selected_record().is_none() {
            state.mobile_vault_detail_open = false;
        }
        return;
    }

    if save_clicked {
        if draft.title.trim().is_empty() {
            state.show_toast("请填写记录名称");
            state.editing_record = Some(draft);
            return;
        }
        draft
            .custom_fields
            .retain(|cf| !cf.key.trim().is_empty() || !cf.value.trim().is_empty());
        let id = state.vault.upsert(draft);
        state.selected_record_id = Some(id);
        state.editing_record = None;
        state.creating_new_record = false;
        let _ = state.save_vault_to_disk();
        state.show_toast("已保存凭证记录到本地加密保险库");
        return;
    }

    state.editing_record = Some(draft);
}

fn form_field_label(ui: &mut Ui, palette: &ThemePalette, text: &str) {
    ui.label(typography::label_sm(text).color(palette.text_secondary));
}

fn framed_text_input(
    ui: &mut Ui,
    palette: &ThemePalette,
    value: &mut String,
    placeholder: &str,
    monospace: bool,
    password: bool,
) -> egui::Response {
    let mut inner_resp: Option<egui::Response> = None;
    Frame::new()
        .fill(palette.input)
        .stroke(palette.stroke_subtle())
        .corner_radius(radius::sm())
        .inner_margin(Margin::symmetric(10, 6))
        .show(ui, |ui| {
            let font = if monospace {
                typography::font_mono_code()
            } else {
                typography::font_body()
            };
            let resp = ui.add(
                TextEdit::singleline(value)
                    .frame(false)
                    .password(password)
                    .desired_width(f32::INFINITY)
                    .font(font.clone())
                    .text_color(palette.text_primary)
                    .hint_text(RichText::new(placeholder).font(font).color(palette.text_muted)),
            );
            inner_resp = Some(resp);
        });
    inner_resp.expect("framed_text_input always adds TextEdit")
}

fn selectable_tag_chip(
    ui: &mut Ui,
    palette: &ThemePalette,
    dot_color: Color32,
    text: &str,
    selected: bool,
) -> egui::Response {
    let font = typography::font_label_sm();
    let fg = if selected {
        palette.text_primary
    } else {
        palette.text_secondary
    };
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, fg);
    let desired = vec2(22.0 + galley.size().x + 10.0, 24.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

    if ui.is_rect_visible(rect) {
        let bg = if selected {
            palette.surface_active
        } else if response.hovered() {
            palette.surface_hover
        } else {
            palette.surface
        };
        let stroke = if selected {
            Stroke::new(1.0, palette.primary)
        } else {
            palette.stroke_subtle()
        };
        let painter = ui.painter();
        painter.rect(rect, radius::pill(), bg, stroke, StrokeKind::Inside);
        let cy = rect.center().y;
        painter.circle_filled(pos2(rect.left() + 11.0, cy), 3.0, dot_color);
        painter.galley(pos2(rect.left() + 20.0, cy - galley.size().y * 0.5), galley, fg);
    }

    response
}

// ============================================================================
// Reusable Random Password Generator Controls (Desktop Edit + Mobile M2 Sheet)
// ============================================================================

/// Render the Random Password Generator controls (matching `m2/code.html` and `light_4/code.html`).
/// Returns `true` when the user clicks the primary apply button (`apply_label`).
fn show_password_generator_controls(
    ui: &mut Ui,
    state: &mut AppState,
    palette: &ThemePalette,
    apply_label: &str,
) -> bool {
    let mut apply_clicked = false;
    let strength = evaluate_strength(&state.pwgen_preview);
    let s_color = strength_color(palette, strength);

    ui.spacing_mut().item_spacing = vec2(8.0, 10.0);

    // Header: 随机密码生成器 + Strength indicator ("极强")
    ui.horizontal(|ui| {
        ui.label(typography::section_title("随机密码生成器").color(palette.text_primary));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let text_col = if palette.is_dark {
                s_color
            } else {
                palette.text_primary
            };
            ui.label(typography::label_sm(strength.label_zh()).color(text_col));
            let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
            ui.painter().circle_filled(dot_rect.center(), 3.5, s_color);
        });
    });

    // Generated password monospace box + length indicator ("16 位")
    let pw_box_bg = if palette.is_dark {
        palette.input
    } else {
        palette.surface
    };
    Frame::new()
        .fill(pw_box_bg)
        .stroke(palette.stroke_subtle())
        .corner_radius(radius::sm())
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(
                    egui::Label::new(
                        typography::mono_code(&state.pwgen_preview).color(palette.text_primary),
                    )
                    .truncate(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        typography::mono_sm(format!("{} 位", state.pwgen_config.length))
                            .color(palette.text_secondary),
                    );
                });
            });
        });

    // Length slider (8..=32)
    let mut len = state.pwgen_config.length.clamp(8, 32);
    let slider_resp = ui.scope(|ui| {
        ui.spacing_mut().slider_width = (ui.available_width() - 8.0).max(100.0);
        ui.add(egui::Slider::new(&mut len, 8..=32).show_value(false))
    });
    if slider_resp.inner.changed() {
        state.pwgen_config.length = len;
        state.regenerate_password_preview();
    }

    // 4 Character-class toggle buttons: A-Z / a-z / 0-9 / !@#
    let gap = 8.0;
    let total_w = ui.available_width();
    let toggle_w = ((total_w - gap * 3.0) / 4.0).max(48.0);
    let mut cfg_changed = false;

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        if pwgen_class_toggle(ui, palette, "A-Z", state.pwgen_config.uppercase, toggle_w).clicked()
        {
            state.pwgen_config.uppercase = !state.pwgen_config.uppercase;
            cfg_changed = true;
        }
        if pwgen_class_toggle(ui, palette, "a-z", state.pwgen_config.lowercase, toggle_w).clicked()
        {
            state.pwgen_config.lowercase = !state.pwgen_config.lowercase;
            cfg_changed = true;
        }
        if pwgen_class_toggle(ui, palette, "0-9", state.pwgen_config.digits, toggle_w).clicked() {
            state.pwgen_config.digits = !state.pwgen_config.digits;
            cfg_changed = true;
        }
        if pwgen_class_toggle(ui, palette, "!@#", state.pwgen_config.symbols, toggle_w).clicked() {
            state.pwgen_config.symbols = !state.pwgen_config.symbols;
            cfg_changed = true;
        }
    });

    if cfg_changed {
        // Ensure at least one class stays active
        if !state.pwgen_config.uppercase
            && !state.pwgen_config.lowercase
            && !state.pwgen_config.digits
            && !state.pwgen_config.symbols
        {
            state.pwgen_config.lowercase = true;
        }
        state.regenerate_password_preview();
    }

    // 2 Equal-width action buttons: "重新生成" & "使用此密码"
    let btn_gap = 10.0;
    let half_w = ((ui.available_width() - btn_gap) * 0.5).max(80.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = btn_gap;
        if full_width_button(ui, palette, "重新生成", None, half_w, 34.0, false).clicked() {
            state.regenerate_password_preview();
        }
        if full_width_button(ui, palette, apply_label, None, half_w, 34.0, true).clicked() {
            apply_clicked = true;
        }
    });

    apply_clicked
}

fn pwgen_class_toggle(
    ui: &mut Ui,
    palette: &ThemePalette,
    label: &str,
    active: bool,
    width: f32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 28.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let bg = if active {
            if palette.is_dark {
                palette.surface_active
            } else {
                palette.surface
            }
        } else if response.hovered() {
            palette.surface_hover
        } else {
            palette.input
        };
        let border = if active {
            Stroke::new(1.0, palette.tint(palette.primary, 160))
        } else {
            palette.stroke_subtle()
        };
        let fg = if active {
            palette.text_primary
        } else {
            palette.text_muted
        };
        let painter = ui.painter();
        painter.rect(rect, radius::xs(), bg, border, StrokeKind::Inside);
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            typography::font_mono_sm(),
            fg,
        );
    }
    response
}

fn full_width_button(
    ui: &mut Ui,
    palette: &ThemePalette,
    label: &str,
    icon: Option<IconKind>,
    width: f32,
    height: f32,
    primary: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    if ui.is_rect_visible(rect) {
        let (bg, border, fg) = if primary {
            let bg = if response.is_pointer_button_down_on() || response.hovered() {
                palette.primary_hover
            } else {
                palette.primary
            };
            (bg, Stroke::NONE, palette.on_accent)
        } else {
            let bg = if response.is_pointer_button_down_on() {
                palette.surface_active
            } else if response.hovered() {
                palette.surface_hover
            } else {
                palette.surface
            };
            (bg, palette.stroke_strong(), palette.text_primary)
        };
        let painter = ui.painter();
        painter.rect(rect, radius::sm(), bg, border, StrokeKind::Inside);

        let galley = painter.layout_no_wrap(label.to_owned(), typography::font_label(), fg);
        let icon_w = if icon.is_some() { 14.0 } else { 0.0 };
        let gap = if icon.is_some() { 6.0 } else { 0.0 };
        let total = icon_w + gap + galley.size().x;
        let sx = rect.center().x - total * 0.5;
        let cy = rect.center().y;
        if let Some(kind) = icon {
            paint_icon(
                painter,
                Rect::from_center_size(pos2(sx + 7.0, cy), Vec2::splat(14.0)),
                kind,
                fg,
            );
        }
        painter.galley(pos2(sx + icon_w + gap, cy - galley.size().y * 0.5), galley, fg);
    }
    response
}

// ============================================================================
// Mobile Vault Screens (M1 List + M2 Detail & Password Generator Sheet)
// ============================================================================

/// Mobile Vault screen (M1 list & M2 record detail + password generator bottom sheet).
pub fn show_mobile(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    if state.editing_record.is_some() {
        show_mobile_edit(ui, state, palette);
    } else if state.mobile_vault_detail_open {
        show_mobile_detail(ui, state, palette);
    } else {
        show_mobile_list(ui, state, palette);
    }

    show_vault_modals(ui.ctx(), state, palette);
}

fn show_mobile_list(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    let panel_rect = ui.max_rect();

    // 1. Top Header: "保险库" + green "P2P 已同步" status pill + Lock icon button
    Frame::new()
        .fill(palette.canvas)
        .inner_margin(Margin {
            left: 16,
            right: 16,
            top: 14,
            bottom: 8,
        })
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(typography::page_title("保险库").color(palette.text_primary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if icon_button_sized(ui, palette, IconKind::Lock, 32.0, 15.0, "立即锁定")
                        .clicked()
                    {
                        state.lock_now();
                    }
                    let (dot_col, sync_txt) = if state.identity.p2p_enabled {
                        (palette.security, "P2P 已同步")
                    } else {
                        (palette.text_muted, "离线模式")
                    };
                    status_pill(ui, palette, dot_col, sync_txt);
                });
            });
        });

    // 2. Search Bar
    Frame::new()
        .fill(palette.canvas)
        .inner_margin(Margin {
            left: 16,
            right: 16,
            top: 2,
            bottom: 8,
        })
        .show(ui, |ui| {
            search_input(
                ui,
                palette,
                &mut state.vault_search,
                "搜索链接、账号、标签...",
                None,
            );
        });

    // 3. Horizontal Scrollable Filter Chips
    let tag_names: Vec<String> = state
        .vault
        .tag_groups
        .iter()
        .map(|g| g.name.clone())
        .collect();

    Frame::new()
        .fill(palette.canvas)
        .inner_margin(Margin {
            left: 16,
            right: 16,
            top: 0,
            bottom: 8,
        })
        .show(ui, |ui| {
            ScrollArea::horizontal()
                .id_salt("mobile_vault_filter_chips")
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if mobile_filter_chip(
                            ui,
                            palette,
                            "全部",
                            state.vault_filter == VaultFilter::All,
                        )
                        .clicked()
                        {
                            state.vault_filter = VaultFilter::All;
                        }
                        if mobile_filter_chip(
                            ui,
                            palette,
                            "置顶",
                            state.vault_filter == VaultFilter::Favorites,
                        )
                        .clicked()
                        {
                            state.vault_filter = VaultFilter::Favorites;
                        }
                        for name in tag_names {
                            let active =
                                matches!(&state.vault_filter, VaultFilter::Tag(t) if t == &name);
                            if mobile_filter_chip(ui, palette, &name, active).clicked() {
                                state.vault_filter = VaultFilter::Tag(name);
                            }
                        }
                    });
                });
        });

    // 4. Vertical Scrollable Touch Cards (12px radius)
    let records: Vec<VaultRecord> = state
        .vault
        .search(&state.vault_filter, &state.vault_search)
        .into_iter()
        .cloned()
        .collect();

    ScrollArea::vertical()
        .id_salt("mobile_vault_cards_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Frame::new()
                .inner_margin(Margin {
                    left: 16,
                    right: 16,
                    top: 2,
                    bottom: 76,
                })
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 10.0);
                    if records.is_empty() {
                        show_empty_vault_list(ui, state, palette);
                        return;
                    }
                    for rec in &records {
                        show_mobile_vault_card(ui, state, palette, rec);
                    }
                });
        });

    // 5. Floating bottom-right blue "+" FAB (placed strictly inside panel_rect for native & preview)
    let fab_size = 48.0;
    let fab_rect = Rect::from_min_size(
        pos2(
            panel_rect.right() - 18.0 - fab_size,
            panel_rect.bottom() - 18.0 - fab_size,
        ),
        Vec2::splat(fab_size),
    );
    let mut fab_ui = ui.new_child(UiBuilder::new().max_rect(fab_rect));
    let (r, resp) = fab_ui.allocate_exact_size(Vec2::splat(fab_size), Sense::click());
    if fab_ui.is_rect_visible(r) {
        let bg = if resp.is_pointer_button_down_on() || resp.hovered() {
            palette.primary_hover
        } else {
            palette.primary
        };
        fab_ui.painter().circle_filled(r.center(), fab_size * 0.5, bg);
        paint_icon(
            fab_ui.painter(),
            Rect::from_center_size(r.center(), Vec2::splat(20.0)),
            IconKind::Plus,
            palette.on_accent,
        );
    }
    if resp.on_hover_text("新建记录").clicked() {
        state.editing_record = Some(new_blank_record());
        state.creating_new_record = true;
        state.mobile_vault_detail_open = true;
    }
}

fn mobile_filter_chip(
    ui: &mut Ui,
    palette: &ThemePalette,
    label: &str,
    active: bool,
) -> egui::Response {
    let font = typography::font_label_sm();
    let fg = if active {
        palette.on_accent
    } else {
        palette.text_secondary
    };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, fg);
    let desired = vec2(galley.size().x + 24.0, 26.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

    if ui.is_rect_visible(rect) {
        let (bg, border) = if active {
            (palette.primary, Stroke::NONE)
        } else if response.hovered() {
            (palette.surface_hover, palette.stroke_strong())
        } else {
            (palette.surface, palette.stroke_subtle())
        };
        let painter = ui.painter();
        painter.rect(rect, radius::pill(), bg, border, StrokeKind::Inside);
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

fn show_mobile_vault_card(
    ui: &mut Ui,
    state: &mut AppState,
    palette: &ThemePalette,
    rec: &VaultRecord,
) {
    let mut open_detail = false;
    let mut open_url = false;
    let mut copy_user = false;
    let mut copy_pass = false;

    Frame::new()
        .fill(palette.surface)
        .stroke(palette.stroke_subtle())
        .corner_radius(radius::lg())
        .inner_margin(Margin::same(spacing::CARD_PADDING as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(0.0, 10.0);

            // Clickable top summary -> opens M2 detail
            let top_resp = ui
                .horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    let avatar_bg = palette.avatar_color(badge_tone_to_avatar_tone(rec.badge_tone));
                    initial_avatar(
                        ui,
                        palette,
                        record_badge_char(rec),
                        avatar_bg,
                        36.0,
                        false,
                        None,
                    );
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            ui.add(
                                egui::Label::new(
                                    typography::label(&rec.title).color(palette.text_primary),
                                )
                                .truncate(),
                            );
                            if rec.favorite {
                                let (sr, _) =
                                    ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                                paint_icon(
                                    ui.painter(),
                                    sr,
                                    IconKind::StarFilled,
                                    palette.warning,
                                );
                            }
                        });
                        let sub = format!("{} · {}", rec.url_summary(), rec.username);
                        ui.add(
                            egui::Label::new(
                                typography::mono_sm(sub).color(palette.text_secondary),
                            )
                            .truncate(),
                        );
                    });
                })
                .response;

            if top_resp.interact(Sense::click()).clicked() {
                open_detail = true;
            }

            divider(ui, palette);

            // 3 Equal-width quick-action buttons
            let gap = 8.0;
            let btn_w = ((ui.available_width() - gap * 2.0) / 3.0).max(60.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                if mobile_card_action_btn(ui, palette, "打开链接", btn_w, true).clicked() {
                    open_url = true;
                }
                if mobile_card_action_btn(ui, palette, "复制账号", btn_w, false).clicked() {
                    copy_user = true;
                }
                if mobile_card_action_btn(ui, palette, "复制密码", btn_w, false).clicked() {
                    copy_pass = true;
                }
            });
        });

    if open_url {
        state.vault.mark_opened(&rec.id);
        state.open_url(&rec.url);
    } else if copy_user {
        state.copy_plain(&rec.username, "账号");
    } else if copy_pass {
        state.copy_secret_with_autoclear(&rec.password, "已复制密码");
    } else if open_detail {
        state.selected_record_id = Some(rec.id.clone());
        state.mobile_vault_detail_open = true;
        state.detail_show_password = false;
    }
}

fn mobile_card_action_btn(
    ui: &mut Ui,
    palette: &ThemePalette,
    label: &str,
    width: f32,
    accent_text: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 28.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let base_bg = if palette.is_dark {
            palette.input
        } else {
            palette.canvas
        };
        let bg = if response.is_pointer_button_down_on() {
            palette.surface_active
        } else if response.hovered() {
            palette.surface_hover
        } else {
            base_bg
        };
        let fg = if accent_text && palette.is_dark {
            palette.primary
        } else {
            palette.text_primary
        };
        let painter = ui.painter();
        painter.rect(rect, radius::sm(), bg, palette.stroke_subtle(), StrokeKind::Inside);
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            typography::font_label_sm(),
            fg,
        );
    }
    response
}

fn show_mobile_edit(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    TopBottomPanel::top("mobile_edit_topbar")
        .exact_height(48.0)
        .frame(
            Frame::new()
                .fill(palette.sidebar)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::symmetric(12, 8)),
        )
        .show_inside(ui, |ui| {
            let rect = ui.max_rect().expand2(vec2(12.0, 8.0));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if icon_button_sized(ui, palette, IconKind::ArrowLeft, 30.0, 15.0, "返回").clicked()
                {
                    state.editing_record = None;
                    state.creating_new_record = false;
                    if state.selected_record().is_none() {
                        state.mobile_vault_detail_open = false;
                    }
                }
                let title = if state.creating_new_record {
                    "新建记录"
                } else {
                    "编辑记录"
                };
                ui.label(typography::section_title(title).color(palette.text_primary));
            });
            paint_bottom_border(ui, rect, palette);
        });

    egui::CentralPanel::default()
        .frame(
            Frame::new()
                .fill(palette.canvas)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::ZERO),
        )
        .show_inside(ui, |ui| {
            ScrollArea::vertical()
                .id_salt("mobile_edit_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    Frame::new()
                        .inner_margin(Margin::same(14))
                        .show(ui, |ui| {
                            show_edit_form_body(ui, state, palette, true);
                        });
                });
        });
}

fn show_mobile_detail(ui: &mut Ui, state: &mut AppState, palette: &ThemePalette) {
    let Some(rec) = state.selected_record().cloned() else {
        state.mobile_vault_detail_open = false;
        return;
    };

    // 1. Top App Bar (48px, palette.sidebar, 1px bottom border)
    TopBottomPanel::top("mobile_detail_topbar")
        .exact_height(48.0)
        .frame(
            Frame::new()
                .fill(palette.sidebar)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::symmetric(12, 8)),
        )
        .show_inside(ui, |ui| {
            let bar_rect = ui.max_rect().expand2(vec2(12.0, 8.0));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if icon_button_sized(ui, palette, IconKind::ArrowLeft, 30.0, 15.0, "返回").clicked()
                {
                    state.mobile_vault_detail_open = false;
                }
                ui.label(typography::section_title("记录详情").color(palette.text_primary));

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if compact_surface_button(ui, palette, "编辑").clicked() {
                        state.editing_record = Some(rec.clone());
                        state.creating_new_record = false;
                    }

                    // Tox Share Icon
                    let (send_rect, send_resp) =
                        ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
                    if send_resp.hovered() {
                        ui.painter()
                            .rect_filled(send_rect, radius::sm(), palette.surface_hover);
                    }
                    paint_icon(
                        ui.painter(),
                        Rect::from_center_size(send_rect.center(), Vec2::splat(15.0)),
                        IconKind::Send,
                        palette.security,
                    );
                    if send_resp.on_hover_text("通过 Tox 分享").clicked() {
                        state.share_credential_modal = Some(rec.clone());
                    }

                    // Star Favorite Icon
                    let (star_rect, star_resp) =
                        ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
                    if star_resp.hovered() {
                        ui.painter()
                            .rect_filled(star_rect, radius::sm(), palette.surface_hover);
                    }
                    paint_icon(
                        ui.painter(),
                        Rect::from_center_size(star_rect.center(), Vec2::splat(15.0)),
                        if rec.favorite {
                            IconKind::StarFilled
                        } else {
                            IconKind::Star
                        },
                        if rec.favorite {
                            palette.warning
                        } else {
                            palette.text_muted
                        },
                    );
                    if star_resp.on_hover_text("切换置顶收藏").clicked() {
                        let _ = state.vault.toggle_favorite(&rec.id);
                        let _ = state.save_vault_to_disk();
                    }
                });
            });
            paint_bottom_border(ui, bar_rect, palette);
        });

    // 4. Bottom Sheet: 随机密码生成器 (pinned cleanly at bottom when mobile_pwgen_open == true)
    if state.mobile_pwgen_open {
        TopBottomPanel::bottom("mobile_pwgen_bottom_sheet")
            .frame(
                Frame::new()
                    .fill(palette.sidebar)
                    .stroke(palette.stroke_strong())
                    .corner_radius(CornerRadius {
                        nw: 12,
                        ne: 12,
                        sw: 0,
                        se: 0,
                    })
                    .inner_margin(Margin::symmetric(16, 14)),
            )
            .show_inside(ui, |ui| {
                if show_password_generator_controls(ui, state, palette, "使用此密码") {
                    let new_pw = state.pwgen_preview.clone();
                    if let Some(target) = state.vault.get_mut(&rec.id) {
                        target.password = new_pw.clone();
                    }
                    let _ = state.save_vault_to_disk();
                    state.copy_secret_with_autoclear(&new_pw, "已更新并复制新密码");
                }
            });
    }

    // 2 & 3. Scrollable Header Summary Card + Divided Credential Fields Card
    egui::CentralPanel::default()
        .frame(
            Frame::new()
                .fill(palette.canvas)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::ZERO),
        )
        .show_inside(ui, |ui| {
            ScrollArea::vertical()
                .id_salt("mobile_detail_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    Frame::new()
                        .inner_margin(Margin::symmetric(16, 12))
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing = vec2(0.0, 10.0);

                            // Header Summary Card (44px badge, title, tags, full-width CTA)
                            Frame::new()
                                .fill(palette.surface)
                                .stroke(palette.stroke_subtle())
                                .corner_radius(radius::lg())
                                .inner_margin(Margin::same(12))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.spacing_mut().item_spacing = vec2(0.0, 10.0);

                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 12.0;
                                        let avatar_bg = palette.avatar_color(
                                            badge_tone_to_avatar_tone(rec.badge_tone),
                                        );
                                        initial_avatar(
                                            ui,
                                            palette,
                                            record_badge_char(&rec),
                                            avatar_bg,
                                            44.0,
                                            false,
                                            None,
                                        );
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 4.0;
                                            ui.add(
                                                egui::Label::new(
                                                    typography::section_title(&rec.title)
                                                        .color(palette.text_primary),
                                                )
                                                .truncate(),
                                            );
                                            ui.horizontal_wrapped(|ui| {
                                                ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                                                for tag in &rec.tags {
                                                    mobile_small_tag(ui, palette, tag);
                                                }
                                            });
                                        });
                                    });

                                    let cta_w = ui.available_width();
                                    if full_width_button(
                                        ui,
                                        palette,
                                        "在浏览器中打开链接",
                                        Some(IconKind::ExternalLink),
                                        cta_w,
                                        34.0,
                                        true,
                                    )
                                    .clicked()
                                    {
                                        state.vault.mark_opened(&rec.id);
                                        state.open_url(&rec.url);
                                    }
                                });

                            // Divided Credential Fields Card
                            Frame::new()
                                .fill(palette.surface)
                                .stroke(palette.stroke_subtle())
                                .corner_radius(radius::lg())
                                .inner_margin(Margin::ZERO)
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.spacing_mut().item_spacing = Vec2::ZERO;

                                    // 链接
                                    mobile_field_row(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            let left_w = (ui.available_width() - 38.0).max(120.0);
                                            ui.allocate_ui(vec2(left_w, 34.0), |ui| {
                                                ui.vertical(|ui| {
                                                    ui.spacing_mut().item_spacing.y = 2.0;
                                                    ui.label(
                                                        typography::caption("链接")
                                                            .color(palette.text_secondary),
                                                    );
                                                    ui.add(
                                                        egui::Label::new(
                                                            typography::mono_sm(&rec.url)
                                                                .color(palette.text_primary),
                                                        )
                                                        .truncate(),
                                                    );
                                                });
                                            });
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if icon_button_sized(
                                                        ui,
                                                        palette,
                                                        IconKind::Copy,
                                                        30.0,
                                                        14.0,
                                                        "复制链接",
                                                    )
                                                    .clicked()
                                                    {
                                                        state.copy_plain(&rec.url, "链接");
                                                    }
                                                },
                                            );
                                        });
                                    });

                                    divider(ui, palette);

                                    // 账号
                                    mobile_field_row(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing.y = 2.0;
                                                ui.label(
                                                    typography::caption("账号")
                                                        .color(palette.text_secondary),
                                                );
                                                ui.label(
                                                    typography::mono_code(&rec.username)
                                                        .color(palette.text_primary),
                                                );
                                            });
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if mobile_pill_btn(ui, palette, "复制")
                                                        .clicked()
                                                    {
                                                        state.copy_plain(&rec.username, "账号");
                                                    }
                                                },
                                            );
                                        });
                                    });

                                    divider(ui, palette);

                                    // 密码
                                    mobile_field_row(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing.y = 2.0;
                                                ui.label(
                                                    typography::caption("密码")
                                                        .color(palette.text_secondary),
                                                );
                                                let pw = if state.detail_show_password {
                                                    rec.password.clone()
                                                } else {
                                                    "••••••••••••••••".to_owned()
                                                };
                                                ui.label(
                                                    typography::mono_code(pw)
                                                        .color(palette.text_primary),
                                                );
                                            });
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    ui.spacing_mut().item_spacing.x = 6.0;
                                                    if mobile_pill_btn(ui, palette, "复制")
                                                        .clicked()
                                                    {
                                                        state.copy_secret_with_autoclear(
                                                            &rec.password,
                                                            "已复制密码",
                                                        );
                                                    }
                                                    let eye = if state.detail_show_password {
                                                        IconKind::EyeOff
                                                    } else {
                                                        IconKind::Eye
                                                    };
                                                    if mobile_round_icon_btn(
                                                        ui, palette, eye, "显示/隐藏密码",
                                                    )
                                                    .clicked()
                                                    {
                                                        state.detail_show_password =
                                                            !state.detail_show_password;
                                                    }
                                                },
                                            );
                                        });
                                    });

                                    divider(ui, palette);

                                    // 扩展字段
                                    mobile_field_row(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 2.0;
                                            ui.label(
                                                typography::caption("扩展字段")
                                                    .color(palette.text_secondary),
                                            );
                                            if rec.custom_fields.is_empty() {
                                                ui.label(
                                                    typography::caption("无")
                                                        .color(palette.text_muted),
                                                );
                                            } else {
                                                let joined = rec
                                                    .custom_fields
                                                    .iter()
                                                    .map(|cf| format!("{}: {}", cf.key, cf.value))
                                                    .collect::<Vec<_>>()
                                                    .join("  ·  ");
                                                ui.add(
                                                    egui::Label::new(
                                                        typography::mono_sm(joined)
                                                            .color(palette.text_primary),
                                                    )
                                                    .wrap(),
                                                );
                                            }
                                        });
                                    });

                                    divider(ui, palette);

                                    // 备注
                                    mobile_field_row(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 2.0;
                                            ui.label(
                                                typography::caption("备注")
                                                    .color(palette.text_secondary),
                                            );
                                            let notes = if rec.notes.trim().is_empty() {
                                                "暂无备注"
                                            } else {
                                                rec.notes.as_str()
                                            };
                                            ui.add(
                                                egui::Label::new(
                                                    typography::body(notes)
                                                        .color(palette.text_primary),
                                                )
                                                .wrap(),
                                            );
                                        });
                                    });
                                });

                            // Toggle button to open/close Random Password Generator when collapsed
                            if !state.mobile_pwgen_open {
                                let w = ui.available_width();
                                if full_width_button(
                                    ui,
                                    palette,
                                    "打开随机密码生成器",
                                    Some(IconKind::KeyRound),
                                    w,
                                    34.0,
                                    false,
                                )
                                .clicked()
                                {
                                    state.mobile_pwgen_open = true;
                                }
                            }
                        });
                });
        });
}

fn mobile_field_row(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    Frame::new()
        .inner_margin(Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
}

fn mobile_small_tag(ui: &mut Ui, palette: &ThemePalette, text: &str) {
    let font = typography::font_label_sm();
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, palette.text_secondary);
    let desired = vec2(galley.size().x + 14.0, 20.0);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    if ui.is_rect_visible(rect) {
        let bg = if palette.is_dark {
            palette.input
        } else {
            palette.canvas
        };
        ui.painter().rect(
            rect,
            radius::pill(),
            bg,
            palette.stroke_subtle(),
            StrokeKind::Inside,
        );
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

fn mobile_pill_btn(ui: &mut Ui, palette: &ThemePalette, label: &str) -> egui::Response {
    let font = typography::font_label_sm();
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, palette.text_primary);
    let desired = vec2((galley.size().x + 20.0).max(46.0), 26.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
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
        ui.painter().rect(
            rect,
            radius::pill(),
            bg,
            palette.stroke_strong(),
            StrokeKind::Inside,
        );
        ui.painter().galley(
            pos2(
                rect.center().x - galley.size().x * 0.5,
                rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            palette.text_primary,
        );
    }
    response
}

fn mobile_round_icon_btn(
    ui: &mut Ui,
    palette: &ThemePalette,
    icon: IconKind,
    tooltip: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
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
        ui.painter().rect(
            rect,
            radius::pill(),
            bg,
            palette.stroke_subtle(),
            StrokeKind::Inside,
        );
        paint_icon(
            ui.painter(),
            Rect::from_center_size(rect.center(), Vec2::splat(13.0)),
            icon,
            palette.text_secondary,
        );
    }
    response.on_hover_text(tooltip)
}

// ============================================================================
// Vault Modals (Tox Credential Share Picker + Delete Confirmation Dialog)
// ============================================================================

fn show_vault_modals(ctx: &egui::Context, state: &mut AppState, palette: &ThemePalette) {
    if let Some(rec) = state.share_credential_modal.clone() {
        show_share_credential_modal(ctx, state, palette, &rec);
    }
    if let Some(del_id) = state.delete_confirm_record_id.clone() {
        show_delete_confirm_modal(ctx, state, palette, &del_id);
    }
}

fn modal_backdrop(ctx: &egui::Context, id: &str, palette: &ThemePalette) -> bool {
    let screen = ctx.content_rect();
    let mut clicked = false;
    Area::new(Id::new(id))
        .order(Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            let alpha = if palette.is_dark { 150 } else { 90 };
            ui.painter()
                .rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(alpha));
            if resp.clicked() {
                clicked = true;
            }
        });
    clicked
}

fn show_share_credential_modal(
    ctx: &egui::Context,
    state: &mut AppState,
    palette: &ThemePalette,
    rec: &VaultRecord,
) {
    if modal_backdrop(ctx, "vault_share_modal_backdrop", palette)
        || ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
    {
        state.share_credential_modal = None;
        return;
    }

    let modal_w = (ctx.content_rect().width() - 32.0).clamp(300.0, 440.0);
    let friends: Vec<(String, String, char, OnlineStatus)> = state
        .messenger
        .friends
        .iter()
        .map(|f| (f.id.clone(), f.name.clone(), f.avatar_char, f.status))
        .collect();

    let mut chosen_friend: Option<(String, String)> = None;
    let mut close_modal = false;

    Area::new(Id::new("vault_share_modal"))
        .order(Order::Foreground)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            Frame::new()
                .fill(palette.surface)
                .stroke(palette.stroke_strong())
                .corner_radius(radius::lg())
                .shadow(Shadow::NONE)
                .inner_margin(Margin::same(18))
                .show(ui, |ui| {
                    ui.set_width(modal_w);
                    ui.spacing_mut().item_spacing = vec2(8.0, 12.0);

                    // Header
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                        paint_icon(ui.painter(), ir, IconKind::Send, palette.security);
                        ui.label(
                            typography::section_title("通过 Tox 加密分享凭证")
                                .color(palette.text_primary),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon_button_sized(ui, palette, IconKind::X, 26.0, 13.0, "关闭")
                                .clicked()
                            {
                                close_modal = true;
                            }
                        });
                    });

                    // Credential preview banner
                    Frame::new()
                        .fill(palette.canvas)
                        .stroke(palette.stroke_subtle())
                        .corner_radius(radius::md())
                        .inner_margin(Margin::same(10))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                let bg = palette
                                    .avatar_color(badge_tone_to_avatar_tone(rec.badge_tone));
                                initial_avatar(
                                    ui,
                                    palette,
                                    record_badge_char(rec),
                                    bg,
                                    32.0,
                                    false,
                                    None,
                                );
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.label(
                                        typography::label(&rec.title).color(palette.text_primary),
                                    );
                                    ui.label(
                                        typography::mono_sm(format!(
                                            "{} · {}",
                                            rec.url_summary(),
                                            rec.username
                                        ))
                                        .color(palette.text_secondary),
                                    );
                                });
                            });
                        });

                    ui.label(
                        typography::label_sm("选择接收联系人（端到端加密点对点发送）")
                            .color(palette.text_secondary),
                    );

                    // Friend picker list
                    ScrollArea::vertical()
                        .id_salt("vault_share_friend_list")
                        .max_height(220.0)
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 6.0;
                            if friends.is_empty() {
                                ui.label(
                                    typography::caption("暂无已添加的 Tox 联系人")
                                        .color(palette.text_muted),
                                );
                            }
                            for (fid, fname, avatar_ch, status) in &friends {
                                let dot = match status {
                                    OnlineStatus::Online => palette.security,
                                    OnlineStatus::Away => palette.warning,
                                    OnlineStatus::Busy => palette.danger,
                                    OnlineStatus::Offline => palette.text_muted,
                                };
                                Frame::new()
                                    .fill(palette.canvas)
                                    .stroke(palette.stroke_subtle())
                                    .corner_radius(radius::sm())
                                    .inner_margin(Margin::symmetric(10, 8))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            initial_avatar(
                                                ui,
                                                palette,
                                                *avatar_ch,
                                                palette.avatar_blue,
                                                30.0,
                                                true,
                                                Some(dot),
                                            );
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing.y = 1.0;
                                                ui.label(
                                                    typography::label(fname)
                                                        .color(palette.text_primary),
                                                );
                                                let st_lbl = match status {
                                                    OnlineStatus::Online => "在线 · 直连可用",
                                                    OnlineStatus::Away => "离开",
                                                    OnlineStatus::Busy => "忙碌",
                                                    OnlineStatus::Offline => "离线 · 上线后投递",
                                                };
                                                ui.label(
                                                    typography::caption(st_lbl)
                                                        .color(palette.text_secondary),
                                                );
                                            });
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if primary_button(
                                                        ui,
                                                        palette,
                                                        "发送",
                                                        Some(IconKind::Send),
                                                    )
                                                    .clicked()
                                                    {
                                                        chosen_friend =
                                                            Some((fid.clone(), fname.clone()));
                                                    }
                                                },
                                            );
                                        });
                                    });
                            }
                        });

                    divider(ui, palette);

                    ui.horizontal(|ui| {
                        ui.label(
                            typography::caption("X25519 + ChaCha20-Poly1305 P2P 加密")
                                .color(palette.security),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if secondary_button(ui, palette, "取消", None).clicked() {
                                close_modal = true;
                            }
                        });
                    });
                });
        });

    if let Some((fid, fname)) = chosen_friend {
        let payload = SharedCredentialPayload {
            title: rec.title.clone(),
            url: rec.url.clone(),
            username: rec.username.clone(),
            password: rec.password.clone(),
            tags: rec.tags.clone(),
            notes: rec.notes.clone(),
        };
        match state.messenger.share_credential(&fid, payload) {
            Ok(_) => state.show_toast(format!("已通过 Tox 加密分享给 {fname}")),
            Err(err) => state.show_toast(format!("分享失败: {err}")),
        }
        state.share_credential_modal = None;
    } else if close_modal {
        state.share_credential_modal = None;
    }
}

fn show_delete_confirm_modal(
    ctx: &egui::Context,
    state: &mut AppState,
    palette: &ThemePalette,
    del_id: &str,
) {
    if modal_backdrop(ctx, "vault_delete_modal_backdrop", palette)
        || ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
    {
        state.delete_confirm_record_id = None;
        return;
    }

    let title = state
        .vault
        .get(del_id)
        .map(|r| r.title.clone())
        .unwrap_or_else(|| "此记录".to_owned());

    let modal_w = (ctx.content_rect().width() - 32.0).clamp(290.0, 390.0);
    let mut confirm = false;
    let mut cancel = false;

    Area::new(Id::new("vault_delete_confirm_modal"))
        .order(Order::Foreground)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            Frame::new()
                .fill(palette.surface)
                .stroke(palette.stroke_strong())
                .corner_radius(radius::lg())
                .shadow(Shadow::NONE)
                .inner_margin(Margin::same(20))
                .show(ui, |ui| {
                    ui.set_width(modal_w);
                    ui.spacing_mut().item_spacing = vec2(8.0, 12.0);

                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                        ui.painter().rect(
                            ir,
                            radius::sm(),
                            palette.tint(palette.danger, 36),
                            Stroke::new(1.0, palette.tint(palette.danger, 120)),
                            StrokeKind::Inside,
                        );
                        paint_icon(
                            ui.painter(),
                            Rect::from_center_size(ir.center(), Vec2::splat(15.0)),
                            IconKind::Trash,
                            palette.danger,
                        );
                        ui.label(
                            typography::section_title("确认删除凭证记录？")
                                .color(palette.text_primary),
                        );
                    });

                    ui.add(
                        egui::Label::new(
                            typography::body(format!(
                                "此操作将从本地加密保险库中永久移除「{title}」，删除后无法撤销。"
                            ))
                            .color(palette.text_secondary),
                        )
                        .wrap(),
                    );

                    divider(ui, palette);

                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if danger_button(ui, palette, "确认删除", Some(IconKind::Trash))
                                .clicked()
                            {
                                confirm = true;
                            }
                            if secondary_button(ui, palette, "取消", None).clicked() {
                                cancel = true;
                            }
                        });
                    });
                });
        });

    if confirm {
        state.vault.delete(del_id);
        state.delete_confirm_record_id = None;
        state.detail_show_password = false;
        if state.selected_record_id.as_deref() == Some(del_id) {
            state.selected_record_id = state.vault.records.first().map(|r| r.id.clone());
        }
        state.mobile_vault_detail_open = false;
        let _ = state.save_vault_to_disk();
        state.show_toast(format!("已删除「{title}」"));
    } else if cancel {
        state.delete_confirm_record_id = None;
    }
}
