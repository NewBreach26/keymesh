//! Reusable KeyMesh UI components matching Stitch D2 (Color & Core Components)
//! and D3 (Button & Form Kit) sticker sheets.
//!
//! All widgets are pure `egui` + `Painter`, 1px borders, tonal surface hierarchy,
//! and zero external crate dependencies beyond `egui`.

use egui::{
    Align, Align2, Color32, CornerRadius, Frame, Id, InnerResponse, Layout, Margin, Rect,
    Response, RichText, Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2, pos2, vec2,
};

use crate::icons::{IconKind, paint_icon};
use crate::theme::{ThemePalette, radius, spacing, typography};

/// Solid-color initial avatar (square-rounded or circular) with optional corner status dot.
pub fn initial_avatar(
    ui: &mut Ui,
    palette: &ThemePalette,
    ch: char,
    bg: Color32,
    size: f32,
    rounded_full: bool,
    online_dot: Option<Color32>,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let cr = if rounded_full {
            radius::pill()
        } else {
            radius::md()
        };
        painter.rect_filled(rect, cr, bg);

        let mut buf = [0u8; 4];
        let glyph = ch.encode_utf8(&mut buf);
        let font = egui::FontId::new((size * 0.44).clamp(11.0, 28.0), egui::FontFamily::Proportional);
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            glyph,
            font,
            palette.on_accent,
        );

        if let Some(dot_color) = online_dot {
            let dot_r = (size * 0.14).clamp(3.0, 5.5);
            let center = pos2(rect.right() - dot_r * 0.8, rect.bottom() - dot_r * 0.8);
            painter.circle_filled(center, dot_r + 1.5, palette.surface);
            painter.circle_filled(center, dot_r, dot_color);
        }
    }
    response
}

/// Standard KeyMesh tonal card frame (`surface` fill, 1px `border_subtle`, 12px padding).
pub fn card_frame(palette: &ThemePalette, radius_px: f32) -> Frame {
    Frame::new()
        .fill(palette.surface)
        .stroke(palette.stroke_subtle())
        .corner_radius(radius::px(radius_px))
        .inner_margin(Margin::same(spacing::CARD_PADDING as i8))
}

/// Paint a crisp 2px left accent strip (e.g. `#3B82F6` on active list rows or `#10B981` on E2E cards).
pub fn paint_left_accent(painter: &egui::Painter, rect: Rect, color: Color32) {
    let strip = Rect::from_min_max(rect.min, pos2(rect.left() + 2.0, rect.bottom()));
    painter.rect_filled(strip, CornerRadius::ZERO, color);
}

/// Selectable list row container: draws `surface_active` + a crisp 2px `#3B82F6` left accent bar when `active`.
pub fn active_row_frame<R>(
    ui: &mut Ui,
    palette: &ThemePalette,
    active: bool,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    let fill = if active {
        palette.surface_active
    } else {
        palette.surface
    };
    let stroke = if active {
        palette.stroke_strong()
    } else {
        palette.stroke_subtle()
    };

    let inner = Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(radius::sm())
        .inner_margin(Margin {
            left: 12,
            right: 10,
            top: 8,
            bottom: 8,
        })
        .show(ui, add_contents);

    if active && ui.is_rect_visible(inner.response.rect) {
        let r = inner.response.rect;
        let bar = Rect::from_min_max(
            pos2(r.left() + 1.0, r.top() + 3.0),
            pos2(r.left() + 3.0, r.bottom() - 3.0),
        );
        ui.painter().rect_filled(bar, CornerRadius::same(1), palette.primary);
    }

    inner
}

/// Internal button renderer shared by primary/secondary/danger/security variants.
fn styled_button(
    ui: &mut Ui,
    label: &str,
    icon: Option<IconKind>,
    bg_idle: Color32,
    bg_hover: Color32,
    bg_active: Color32,
    border: Option<Color32>,
    fg: Color32,
    pad_x: f32,
    height: f32,
) -> Response {
    let font = typography::font_label();
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, fg);
    let icon_w = if icon.is_some() { 14.0 } else { 0.0 };
    let icon_gap = if icon.is_some() && !label.is_empty() { 6.0 } else { 0.0 };
    let content_w = icon_w + icon_gap + galley.size().x;
    let desired = vec2((content_w + pad_x * 2.0).max(height), height);

    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
    if ui.is_rect_visible(rect) {
        let enabled = ui.is_enabled();
        let bg = if !enabled {
            bg_idle.linear_multiply(0.55)
        } else if response.is_pointer_button_down_on() {
            bg_active
        } else if response.hovered() {
            bg_hover
        } else {
            bg_idle
        };
        let stroke = match border {
            Some(c) => Stroke::new(1.0, c),
            None => Stroke::NONE,
        };
        let painter = ui.painter();
        painter.rect(rect, radius::sm(), bg, stroke, StrokeKind::Inside);

        let fg_eff = if enabled {
            fg
        } else {
            fg.linear_multiply(0.65)
        };

        let start_x = rect.center().x - content_w * 0.5;
        let cy = rect.center().y;
        if let Some(kind) = icon {
            let icon_rect = Rect::from_center_size(pos2(start_x + icon_w * 0.5, cy), Vec2::splat(14.0));
            paint_icon(painter, icon_rect, kind, fg_eff);
        }
        if !label.is_empty() {
            let text_pos = pos2(
                start_x + icon_w + icon_gap,
                cy - galley.size().y * 0.5,
            );
            painter.galley(text_pos, galley, fg_eff);
        }
    }
    response
}

/// Primary action button (`#3B82F6` -> `#2563EB` hover, white label, 6px radius).
pub fn primary_button(
    ui: &mut Ui,
    palette: &ThemePalette,
    label: &str,
    icon: Option<IconKind>,
) -> Response {
    styled_button(
        ui,
        label,
        icon,
        palette.primary,
        palette.primary_hover,
        palette.primary_hover,
        None,
        palette.on_accent,
        spacing::PANEL_PADDING,
        32.0,
    )
}

/// Secondary tonal button (`surface_hover` bg, `surface_active` hover, 1px `border_strong`).
pub fn secondary_button(
    ui: &mut Ui,
    palette: &ThemePalette,
    label: &str,
    icon: Option<IconKind>,
) -> Response {
    styled_button(
        ui,
        label,
        icon,
        palette.surface_hover,
        palette.surface_active,
        palette.surface_active,
        Some(palette.border_strong),
        palette.text_primary,
        spacing::CARD_PADDING,
        32.0,
    )
}

/// Destructive button (`#EF4444` fill, white label, 6px radius).
pub fn danger_button(
    ui: &mut Ui,
    palette: &ThemePalette,
    label: &str,
    icon: Option<IconKind>,
) -> Response {
    let hover = Color32::from_rgb(0xDC, 0x26, 0x26);
    styled_button(
        ui,
        label,
        icon,
        palette.danger,
        hover,
        hover,
        None,
        palette.on_accent,
        spacing::CARD_PADDING,
        32.0,
    )
}

/// Security / positive action button (`#10B981` fill, e.g. Accept Call).
pub fn security_button(
    ui: &mut Ui,
    palette: &ThemePalette,
    label: &str,
    icon: Option<IconKind>,
) -> Response {
    let hover = Color32::from_rgb(0x05, 0x96, 0x69);
    styled_button(
        ui,
        label,
        icon,
        palette.security,
        hover,
        hover,
        None,
        palette.on_accent,
        spacing::CARD_PADDING,
        32.0,
    )
}

/// Versatile icon-only action button (compact square for rows/toolbars, or circular for voice call controls).
pub fn icon_action_button(
    ui: &mut Ui,
    palette: &ThemePalette,
    icon: IconKind,
    tooltip: &str,
    size: f32,
    circular: bool,
    fill_override: Option<Color32>,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if ui.is_rect_visible(rect) {
        let cr = if circular {
            radius::pill()
        } else {
            radius::sm()
        };
        let (bg, border, fg) = match fill_override {
            Some(fill) => {
                let bg = if response.is_pointer_button_down_on() {
                    fill.linear_multiply(0.82)
                } else if response.hovered() {
                    fill.linear_multiply(0.92)
                } else {
                    fill
                };
                (bg, Stroke::NONE, palette.on_accent)
            }
            None => {
                if response.is_pointer_button_down_on() {
                    (
                        palette.surface_active,
                        Stroke::new(1.0, palette.primary),
                        palette.text_primary,
                    )
                } else if response.hovered() {
                    (
                        palette.surface_hover,
                        Stroke::new(1.0, palette.border_strong),
                        palette.text_primary,
                    )
                } else {
                    let b = if circular {
                        palette.border_strong
                    } else {
                        palette.border_subtle
                    };
                    (
                        palette.surface,
                        Stroke::new(1.0, b),
                        if circular {
                            palette.text_primary
                        } else {
                            palette.text_secondary
                        },
                    )
                }
            }
        };
        let painter = ui.painter();
        painter.rect(rect, cr, bg, border, StrokeKind::Inside);
        let icon_side = (size * 0.48).clamp(12.0, 22.0);
        let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(icon_side));
        paint_icon(painter, icon_rect, icon, fg);
    }
    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

/// Keyboard shortcut keycap pill (`11px` monospace, `4px` radius, `1px border_strong`).
pub fn shortcut_pill(ui: &mut Ui, palette: &ThemePalette, keys: &str) -> Response {
    let font = typography::font_mono_sm();
    let galley = ui
        .painter()
        .layout_no_wrap(keys.to_owned(), font, palette.text_secondary);
    let desired = vec2(galley.size().x + 12.0, (galley.size().y + 4.0).max(19.0));
    let (rect, response) = ui.allocate_exact_size(desired, Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.rect(
            rect,
            radius::xs(),
            palette.surface_hover,
            palette.stroke_strong(),
            StrokeKind::Inside,
        );
        let pos = pos2(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        );
        painter.galley(pos, galley, palette.text_secondary);
    }
    response
}

/// Status pill with leading colored indicator dot (e.g. `在线 · Tox DHT`, `节点连接中`).
pub fn status_pill(
    ui: &mut Ui,
    palette: &ThemePalette,
    dot_color: Color32,
    text: &str,
) -> Response {
    let font = typography::font_label_sm();
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, dot_color);
    let dot_r = 3.0;
    let pad_x = 10.0;
    let gap = 6.0;
    let desired = vec2(
        pad_x * 2.0 + dot_r * 2.0 + gap + galley.size().x,
        (galley.size().y + 8.0).max(22.0),
    );
    let (rect, response) = ui.allocate_exact_size(desired, Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.rect(
            rect,
            radius::pill(),
            palette.input,
            Stroke::new(1.0, palette.tint(dot_color, 110)),
            StrokeKind::Inside,
        );
        let cy = rect.center().y;
        painter.circle_filled(pos2(rect.left() + pad_x + dot_r, cy), dot_r, dot_color);
        painter.galley(
            pos2(
                rect.left() + pad_x + dot_r * 2.0 + gap,
                cy - galley.size().y * 0.5,
            ),
            galley,
            dot_color,
        );
    }
    response
}

/// Compact pill unread/count badge (`99+` cap).
pub fn numeric_badge(ui: &mut Ui, palette: &ThemePalette, count: u32) -> Response {
    let label = if count > 99 {
        "99+".to_owned()
    } else {
        count.to_string()
    };
    let font = typography::font_label_sm();
    let galley = ui.painter().layout_no_wrap(label, font, palette.on_accent);
    let h = 18.0;
    let w = (galley.size().x + 10.0).max(h);
    let (rect, response) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let bg = if count == 0 {
            palette.surface_active
        } else {
            palette.primary
        };
        let fg = if count == 0 {
            palette.text_muted
        } else {
            palette.on_accent
        };
        painter.rect_filled(rect, radius::pill(), bg);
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

/// Native pill toggle switch (`40×20`, smooth knob animation, 1px off-state border).
pub fn toggle_switch(ui: &mut Ui, palette: &ThemePalette, on: &mut bool) -> Response {
    let desired = vec2(40.0, 20.0);
    let (rect, mut response) = ui.allocate_exact_size(desired, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let t = ui.ctx().animate_bool_responsive(response.id, *on);
        let painter = ui.painter();
        let (bg, border, knob) = if *on {
            (palette.primary, Stroke::NONE, palette.on_accent)
        } else {
            (
                palette.surface_active,
                palette.stroke_strong(),
                palette.text_secondary,
            )
        };
        painter.rect(rect, radius::pill(), bg, border, StrokeKind::Inside);
        let knob_r = rect.height() * 0.5 - 2.5;
        let x = egui::lerp((rect.left() + 2.5 + knob_r)..=(rect.right() - 2.5 - knob_r), t);
        painter.circle_filled(pos2(x, rect.center().y), knob_r, knob);
    }
    response
}

/// Horizontal segmented control (e.g. `["深色", "浅色", "跟随系统"]`).
pub fn segmented_control(
    ui: &mut Ui,
    palette: &ThemePalette,
    options: &[&str],
    selected: &mut usize,
) -> Response {
    let mut changed = false;
    let inner = Frame::new()
        .fill(palette.input)
        .stroke(palette.stroke_subtle())
        .corner_radius(radius::sm())
        .inner_margin(Margin::same(3))
        .show(ui, |ui| {
            let count = options.len().max(1);
            let gap = 4.0;
            let total_w = ui.available_width().max((count as f32) * 56.0);
            let seg_w = ((total_w - gap * (count.saturating_sub(1) as f32)) / (count as f32)).max(44.0);
            let seg_h = 26.0;

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (idx, &label) in options.iter().enumerate() {
                    let is_sel = idx == *selected;
                    let (rect, resp) = ui.allocate_exact_size(vec2(seg_w, seg_h), Sense::click());
                    if resp.clicked() && !is_sel {
                        *selected = idx;
                        changed = true;
                    }
                    if ui.is_rect_visible(rect) {
                        let painter = ui.painter();
                        if is_sel {
                            painter.rect_filled(rect, radius::xs(), palette.surface_active);
                        } else if resp.hovered() {
                            painter.rect_filled(rect, radius::xs(), palette.surface_hover);
                        }
                        let fg = if is_sel || resp.hovered() {
                            palette.text_primary
                        } else {
                            palette.text_secondary
                        };
                        painter.text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            label,
                            typography::font_label_sm(),
                            fg,
                        );
                    }
                }
            });
        });

    let mut resp = inner.response;
    if changed {
        resp.mark_changed();
    }
    resp
}

/// Framed search input with leading magnifying-glass icon, optional clear button, and trailing shortcut pill.
///
/// Returns the inner `TextEdit`'s [`Response`] so callers can inspect focus and change events.
pub fn search_input(
    ui: &mut Ui,
    palette: &ThemePalette,
    query: &mut String,
    placeholder: &str,
    shortcut_hint: Option<&str>,
) -> Response {
    let id = ui.make_persistent_id(("keymesh_search_focus", placeholder));
    let was_focused = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(false));
    let border = if was_focused {
        Stroke::new(1.0, palette.primary)
    } else {
        palette.stroke_subtle()
    };

    let mut edit_resp: Option<Response> = None;
    Frame::new()
        .fill(palette.input)
        .stroke(border)
        .corner_radius(radius::sm())
        .inner_margin(Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                paint_icon(ui.painter(), icon_rect, IconKind::Search, palette.text_muted);

                let hint_w = shortcut_hint.map(|s| (s.len() as f32) * 7.5 + 18.0).unwrap_or(0.0);
                let clear_w = if query.is_empty() { 0.0 } else { 20.0 };
                let edit_w = (ui.available_width() - hint_w - clear_w - 8.0).max(60.0);

                let resp = ui.add_sized(
                    vec2(edit_w, 20.0),
                    TextEdit::singleline(query)
                        .frame(false)
                        .font(typography::font_body())
                        .text_color(palette.text_primary)
                        .hint_text(
                            RichText::new(placeholder)
                                .font(typography::font_body())
                                .color(palette.text_muted),
                        ),
                );
                let focused = resp.has_focus();
                ui.ctx().data_mut(|d| d.insert_temp(id, focused));

                if !query.is_empty() {
                    let (x_rect, x_resp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
                    let fg = if x_resp.hovered() {
                        palette.text_primary
                    } else {
                        palette.text_muted
                    };
                    paint_icon(ui.painter(), x_rect.shrink(2.0), IconKind::X, fg);
                    if x_resp.clicked() {
                        query.clear();
                    }
                }

                if let Some(hint) = shortcut_hint {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        shortcut_pill(ui, palette, hint);
                    });
                }

                edit_resp = Some(resp);
            });
        });

    edit_resp.expect("search_input always adds TextEdit")
}

/// Crisp 1px horizontal divider in `border_subtle`.
pub fn divider(ui: &mut Ui, palette: &ThemePalette) {
    let w = ui.available_width().max(1.0);
    let (rect, _) = ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        let y = rect.center().y.round() + 0.5;
        ui.painter().line_segment(
            [pos2(rect.left(), y), pos2(rect.right(), y)],
            palette.stroke_subtle(),
        );
    }
}

/// Key-value detail row (key muted left, value right-aligned in body or monospace).
pub fn key_value_row(
    ui: &mut Ui,
    palette: &ThemePalette,
    key: &str,
    value: &str,
    monospace: bool,
) {
    ui.horizontal(|ui| {
        ui.label(typography::body(key).color(palette.text_secondary));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let val_rt = if monospace {
                typography::mono_code(value).color(palette.text_primary)
            } else {
                typography::body(value).color(palette.text_primary)
            };
            ui.label(val_rt);
        });
    });
}

/// Thin 4px pill-rounded progress bar (`fraction` clamped to `0.0..=1.0`).
pub fn progress_bar_thin(
    ui: &mut Ui,
    palette: &ThemePalette,
    fraction: f32,
    color: Color32,
) -> Response {
    let w = ui.available_width().max(24.0);
    let (rect, response) = ui.allocate_exact_size(vec2(w, 4.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let cr = radius::pill();
        painter.rect_filled(rect, cr, palette.surface_active);
        let frac = fraction.clamp(0.0, 1.0);
        if frac > 0.0 {
            let fill_w = (rect.width() * frac).max(4.0).min(rect.width());
            let fill_rect = Rect::from_min_size(rect.min, vec2(fill_w, rect.height()));
            painter.rect_filled(fill_rect, cr, color);
        }
    }
    response
}

/// Render a crisp black-on-white QR code matrix with a 2-module quiet zone.
///
/// Intentionally decoupled from `keymesh-core`/`qrcode`: callers supply
/// `matrix_size` (modules per side) and `get(x, y) -> bool` (`true` = dark module).
pub fn paint_qr_matrix(
    ui: &mut Ui,
    size_px: f32,
    matrix_size: usize,
    get: impl Fn(usize, usize) -> bool,
) -> Response {
    let side = size_px.max(32.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.rect_filled(rect, radius::sm(), Color32::WHITE);
        if matrix_size > 0 {
            let quiet = 2usize;
            let total = (matrix_size + quiet * 2) as f32;
            let cell = side / total;
            for y in 0..matrix_size {
                for x in 0..matrix_size {
                    if get(x, y) {
                        let x0 = rect.left() + ((x + quiet) as f32) * cell;
                        let y0 = rect.top() + ((y + quiet) as f32) * cell;
                        let x1 = rect.left() + ((x + quiet + 1) as f32) * cell;
                        let y1 = rect.top() + ((y + quiet + 1) as f32) * cell;
                        // Floor/ceil to pixel boundaries to eliminate anti-alias hairlines between modules
                        let m = Rect::from_min_max(
                            pos2(x0.floor(), y0.floor()),
                            pos2(x1.ceil(), y1.ceil()),
                        );
                        painter.rect_filled(m, CornerRadius::ZERO, Color32::BLACK);
                    }
                }
            }
        }
    }
    response
}

/// Interactive design-system showcase rendering the Stitch D2 (Color System & Core Components)
/// and D3 (Buttons & Form Components) boards.
pub fn render_design_system_showcase(ui: &mut Ui, palette: &ThemePalette) {
    // Ephemeral interactive demo state stored in egui's temp memory.
    let id_search = Id::new("keymesh_showcase_search");
    let id_url = Id::new("keymesh_showcase_url");
    let id_err = Id::new("keymesh_showcase_err");
    let id_t1 = Id::new("keymesh_showcase_t1");
    let id_t2 = Id::new("keymesh_showcase_t2");
    let id_seg = Id::new("keymesh_showcase_seg");
    let id_active_row = Id::new("keymesh_showcase_row");

    let mut search = ui
        .ctx()
        .data(|d| d.get_temp::<String>(id_search))
        .unwrap_or_else(|| "ali".to_owned());
    let mut url = ui
        .ctx()
        .data(|d| d.get_temp::<String>(id_url))
        .unwrap_or_else(|| "https://ecs.console.aliyun.com".to_owned());
    let mut err_pwd = ui
        .ctx()
        .data(|d| d.get_temp::<String>(id_err))
        .unwrap_or_else(|| "wrong-master-key".to_owned());
    let mut lock_on_sleep = ui.ctx().data(|d| d.get_temp::<bool>(id_t1).unwrap_or(true));
    let mut offline_mode = ui.ctx().data(|d| d.get_temp::<bool>(id_t2).unwrap_or(false));
    let mut seg_idx = ui
        .ctx()
        .data(|d| d.get_temp::<usize>(id_seg))
        .unwrap_or(if palette.is_dark { 0 } else { 1 });
    let mut active_row = ui
        .ctx()
        .data(|d| d.get_temp::<usize>(id_active_row).unwrap_or(0));

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(spacing::COMPACT_GAP, spacing::CARD_PADDING);

            // =========================================================================
            // D2: KeyMesh 色彩系统与基础组件
            // =========================================================================
            card_frame(palette, radius::MD).show(ui, |ui| {
                ui.horizontal(|ui| {
                    icon_action_button(
                        ui,
                        palette,
                        IconKind::ShieldCheck,
                        "KeyMesh Design System",
                        36.0,
                        false,
                        None,
                    );
                    ui.vertical(|ui| {
                        ui.label(
                            typography::page_title("KeyMesh 色彩系统与基础组件")
                                .color(palette.text_primary),
                        );
                        ui.label(
                            typography::caption(
                                "Rust + egui 原生极低内存工作台视觉规范 · 1px 细边框与色阶层级",
                            )
                            .color(palette.text_secondary),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        status_pill(ui, palette, palette.security, "E2E 原生规范");
                        shortcut_pill(
                            ui,
                            palette,
                            if palette.is_dark {
                                "v1.0.0 · Dark"
                            } else {
                                "v1.0.0 · Light"
                            },
                        );
                    });
                });
            });

            // Section 1: Color Semantics
            card_frame(palette, radius::MD).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        typography::section_title("一、色彩系统 (Color Semantics)")
                            .color(palette.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            typography::caption("Surfaces · Semantic Accents · Light Variant")
                                .color(palette.text_muted),
                        );
                    });
                });
                ui.add_space(4.0);

                let surfaces = [
                    ("Canvas 画布", if palette.is_dark { "#0D1117" } else { "#F6F8FA" }, palette.canvas),
                    ("Sidebar 侧栏", if palette.is_dark { "#11161E" } else { "#EEF2F6" }, palette.sidebar),
                    ("Surface 卡片", if palette.is_dark { "#161C26" } else { "#FFFFFF" }, palette.surface),
                    ("Surface Hover", if palette.is_dark { "#1E2633" } else { "#F1F5F9" }, palette.surface_hover),
                    ("Surface Active", if palette.is_dark { "#232D3D" } else { "#E2E8F0" }, palette.surface_active),
                    ("Input 输入框", if palette.is_dark { "#0F141C" } else { "#FFFFFF" }, palette.input),
                ];

                ui.columns(6, |cols| {
                    for (col, (name, hex_code, color)) in cols.iter_mut().zip(surfaces) {
                        swatch_card(col, palette, name, hex_code, color);
                    }
                });

                ui.add_space(6.0);

                let accents = [
                    ("Primary 主操作", "#3B82F6 → #2563EB", palette.primary),
                    ("Security 安全加密", "#10B981 · E2E / DHT", palette.security),
                    ("Warning 连接与倒计时", "#F59E0B · Away / Sync", palette.warning),
                    ("Danger 危险销毁", "#EF4444 · Hangup / Delete", palette.danger),
                    ("Outgoing 气泡", if palette.is_dark { "#1D3A6E" } else { "#DBEAFE" }, palette.outgoing_bubble),
                ];

                ui.columns(5, |cols| {
                    for (col, (name, hex_code, color)) in cols.iter_mut().zip(accents) {
                        swatch_card(col, palette, name, hex_code, color);
                    }
                });
            });

            // Section 2 & 3: Typography & Shapes
            ui.columns(2, |cols| {
                card_frame(palette, radius::MD).show(&mut cols[0], |ui| {
                    ui.label(
                        typography::section_title("二、字体层级 (Typography)")
                            .color(palette.text_primary),
                    );
                    ui.add_space(4.0);
                    typo_row(ui, palette, typography::display_lg("展示标题 Display Large"), "22px / 600");
                    divider(ui, palette);
                    typo_row(ui, palette, typography::page_title("页面标题 Page Title"), "18px / 600");
                    divider(ui, palette);
                    typo_row(ui, palette, typography::section_title("区块标题 Section Title"), "14px / 600");
                    divider(ui, palette);
                    typo_row(ui, palette, typography::body("正文与列表项内容 Body Copy"), "13px / 400");
                    divider(ui, palette);
                    typo_row(
                        ui,
                        palette,
                        typography::mono_code("https://ecs.console.aliyun.com · 00:08:24"),
                        "12px / Mono",
                    );
                });

                card_frame(palette, radius::MD).show(&mut cols[1], |ui| {
                    ui.label(
                        typography::section_title("三、圆角与边框规范 (Shapes)")
                            .color(palette.text_primary),
                    );
                    ui.add_space(4.0);
                    let shapes = [
                        ("按键标签 xs", "4px", radius::XS),
                        ("按钮输入 sm", "6px", radius::SM),
                        ("卡片气泡 md", "8px", radius::MD),
                        ("悬浮弹窗 lg", "12px", radius::LG),
                    ];
                    ui.columns(2, |sub| {
                        for (i, (label, px, r)) in shapes.iter().enumerate() {
                            Frame::new()
                                .fill(palette.input)
                                .stroke(palette.stroke_strong())
                                .corner_radius(radius::px(*r))
                                .inner_margin(Margin::same(10))
                                .show(&mut sub[i % 2], |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(typography::body(*label).color(palette.text_primary));
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            ui.label(typography::mono_sm(*px).color(palette.text_secondary));
                                        });
                                    });
                                });
                            sub[i % 2].add_space(6.0);
                        }
                    });
                    ui.label(
                        typography::caption(
                            "严格使用 1px 细边框与色阶区分层级，禁止毛玻璃模糊与大投影。",
                        )
                        .color(palette.text_muted),
                    );
                });
            });

            // Section 4: Core UI Components (D2)
            card_frame(palette, radius::MD).show(ui, |ui| {
                ui.label(
                    typography::section_title("四、基础交互组件 (Core Components)")
                        .color(palette.text_primary),
                );
                ui.add_space(4.0);

                ui.horizontal_wrapped(|ui| {
                    let _ = status_pill(ui, palette, palette.security, "在线 · Tox DHT");
                    let _ = status_pill(ui, palette, palette.warning, "节点连接中");
                    let _ = shortcut_pill(ui, palette, "Alt+Space");
                    let _ = shortcut_pill(ui, palette, "Ctrl+C");
                    let _ = numeric_badge(ui, palette, 3);
                    let _ = numeric_badge(ui, palette, 128);
                });

                ui.add_space(4.0);
                let _ = search_input(ui, palette, &mut search, "搜索站点、账号或备注...", Some("ESC"));
                ui.add_space(4.0);

                // Vault row + QR specimen side by side
                ui.columns(2, |cols| {
                    cols[0].label(
                        typography::caption("保险库列表行 (选中态 2px #3B82F6 左边框)")
                            .color(palette.text_muted),
                    );
                    let rows = [
                        ('阿', palette.avatar_amber, "生产环境阿里云控制台", "ecs.console.aliyun.com · ops_admin"),
                        ('林', palette.avatar_emerald, "林晚晴 (Tox P2P)", "76518406F6A9... · 端到端加密"),
                    ];
                    for (idx, (ch, tone, title, sub)) in rows.into_iter().enumerate() {
                        let inner = active_row_frame(&mut cols[0], palette, active_row == idx, |ui| {
                            ui.horizontal(|ui| {
                                initial_avatar(
                                    ui,
                                    palette,
                                    ch,
                                    tone,
                                    34.0,
                                    idx == 1,
                                    if idx == 1 { Some(palette.security) } else { None },
                                );
                                ui.vertical(|ui| {
                                    ui.label(typography::label(title).color(palette.text_primary));
                                    ui.label(typography::mono_sm(sub).color(palette.text_secondary));
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let _ = icon_action_button(
                                        ui,
                                        palette,
                                        IconKind::KeyRound,
                                        "复制密码",
                                        28.0,
                                        false,
                                        None,
                                    );
                                    let _ = icon_action_button(
                                        ui,
                                        palette,
                                        IconKind::ExternalLink,
                                        "打开链接",
                                        28.0,
                                        false,
                                        None,
                                    );
                                });
                            });
                        });
                        if inner.response.interact(Sense::click()).clicked() {
                            active_row = idx;
                        }
                        cols[0].add_space(4.0);
                    }

                    // QR specimen + key/value metadata
                    cols[1].horizontal(|ui| {
                        // Deterministic 21x21 demo QR finder pattern
                        paint_qr_matrix(ui, 92.0, 21, demo_qr_module);
                        ui.vertical(|ui| {
                            ui.label(
                                typography::label("设备配对二维码预览 (Painter 矢量)")
                                    .color(palette.text_primary),
                            );
                            key_value_row(ui, palette, "传输进度", "68%", true);
                            progress_bar_thin(ui, palette, 0.68, palette.security);
                            ui.add_space(4.0);
                            key_value_row(ui, palette, "剪贴板清空", "18s", true);
                            progress_bar_thin(ui, palette, 0.60, palette.warning);
                        });
                    });
                });
            });

            // =========================================================================
            // D3: KeyMesh 按钮与表单组件库
            // =========================================================================
            card_frame(palette, radius::MD).show(ui, |ui| {
                ui.horizontal(|ui| {
                    icon_action_button(
                        ui,
                        palette,
                        IconKind::SlidersHorizontal,
                        "Button & Form Kit",
                        36.0,
                        false,
                        None,
                    );
                    ui.vertical(|ui| {
                        ui.label(
                            typography::page_title("KeyMesh 按钮与表单组件库")
                                .color(palette.text_primary),
                        );
                        ui.label(
                            typography::caption("D3 · Button & Form Kit · 6px 圆角 · 1px 细边框")
                                .color(palette.text_secondary),
                        );
                    });
                });
                ui.add_space(6.0);

                ui.label(
                    typography::section_title("一、按钮与快捷触发器 (Buttons & Quick Triggers)")
                        .color(palette.text_primary),
                );
                ui.horizontal_wrapped(|ui| {
                    let _ = primary_button(ui, palette, "新建记录", Some(IconKind::Plus));
                    ui.add_enabled_ui(false, |ui| {
                        let _ = primary_button(ui, palette, "正在同步...", None);
                    });
                    let _ = secondary_button(ui, palette, "通过 Tox 分享", Some(IconKind::Send));
                    let _ = security_button(ui, palette, "接听通话", Some(IconKind::Phone));
                    let _ = danger_button(ui, palette, "删除记录", Some(IconKind::Trash));
                });

                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(typography::caption("紧凑图标钮 & WebRTC 通话圆钮:").color(palette.text_muted));
                    let _ = icon_action_button(ui, palette, IconKind::ExternalLink, "打开链接", 32.0, false, None);
                    let _ = icon_action_button(ui, palette, IconKind::User, "复制账号", 32.0, false, None);
                    let _ = icon_action_button(ui, palette, IconKind::KeyRound, "复制密码", 32.0, false, None);
                    let _ = icon_action_button(ui, palette, IconKind::MicOff, "静音", 38.0, true, None);
                    let _ = icon_action_button(
                        ui,
                        palette,
                        IconKind::PhoneOff,
                        "挂断通话",
                        38.0,
                        true,
                        Some(palette.danger),
                    );
                });

                ui.add_space(8.0);
                divider(ui, palette);
                ui.add_space(6.0);

                ui.columns(2, |cols| {
                    // Inputs & Validation
                    cols[0].label(
                        typography::section_title("二、表单与密码输入 (Inputs & Validation)")
                            .color(palette.text_primary),
                    );
                    cols[0].add_space(4.0);
                    cols[0].label(typography::label_sm("目标网址").color(palette.text_secondary));
                    Frame::new()
                        .fill(palette.input)
                        .stroke(palette.stroke_subtle())
                        .corner_radius(radius::sm())
                        .inner_margin(Margin::symmetric(10, 6))
                        .show(&mut cols[0], |ui| {
                            ui.add(
                                TextEdit::singleline(&mut url)
                                    .frame(false)
                                    .desired_width(f32::INFINITY)
                                    .font(typography::font_mono_code()),
                            );
                        });

                    cols[0].add_space(6.0);
                    cols[0].label(
                        typography::label_sm("主密码校验（错误态）").color(palette.text_secondary),
                    );
                    Frame::new()
                        .fill(palette.input)
                        .stroke(Stroke::new(1.0, palette.danger))
                        .corner_radius(radius::sm())
                        .inner_margin(Margin::symmetric(10, 6))
                        .show(&mut cols[0], |ui| {
                            ui.add(
                                TextEdit::singleline(&mut err_pwd)
                                    .password(true)
                                    .frame(false)
                                    .desired_width(f32::INFINITY)
                                    .font(typography::font_mono_code()),
                            );
                        });
                    cols[0].label(
                        typography::caption("主密码校验失败，请检查输入法大小写")
                            .color(palette.danger),
                    );

                    // Controls: Toggles & Segmented Control
                    cols[1].label(
                        typography::section_title("三、开关与分段选择器 (Controls)")
                            .color(palette.text_primary),
                    );
                    cols[1].add_space(4.0);
                    Frame::new()
                        .fill(palette.canvas)
                        .stroke(palette.stroke_subtle())
                        .corner_radius(radius::sm())
                        .inner_margin(Margin::same(10))
                        .show(&mut cols[1], |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    typography::body("系统锁屏时立即锁定").color(palette.text_primary),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    toggle_switch(ui, palette, &mut lock_on_sleep);
                                });
                            });
                            divider(ui, palette);
                            ui.horizontal(|ui| {
                                ui.label(
                                    typography::body("纯本地零外联离线模式")
                                        .color(palette.text_secondary),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    toggle_switch(ui, palette, &mut offline_mode);
                                });
                            });
                        });

                    cols[1].add_space(6.0);
                    cols[1].label(
                        typography::label_sm("外观主题分段控制").color(palette.text_secondary),
                    );
                    segmented_control(
                        &mut cols[1],
                        palette,
                        &["深色", "浅色", "跟随系统"],
                        &mut seg_idx,
                    );
                });
            });
        });

    ui.ctx().data_mut(|d| {
        d.insert_temp(id_search, search);
        d.insert_temp(id_url, url);
        d.insert_temp(id_err, err_pwd);
        d.insert_temp(id_t1, lock_on_sleep);
        d.insert_temp(id_t2, offline_mode);
        d.insert_temp(id_seg, seg_idx);
        d.insert_temp(id_active_row, active_row);
    });
}

fn swatch_card(ui: &mut Ui, palette: &ThemePalette, title: &str, code: &str, swatch: Color32) {
    let w = ui.available_width().max(64.0);
    let (rect, _) = ui.allocate_exact_size(vec2(w, 38.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().rect(
            rect,
            radius::sm(),
            swatch,
            palette.stroke_strong(),
            StrokeKind::Inside,
        );
    }
    ui.label(typography::label_sm(title).color(palette.text_primary));
    ui.label(typography::mono_sm(code).color(palette.text_muted));
}

fn typo_row(ui: &mut Ui, palette: &ThemePalette, sample: RichText, spec: &str) {
    ui.horizontal(|ui| {
        ui.label(sample.color(palette.text_primary));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(typography::mono_sm(spec).color(palette.text_muted));
        });
    });
}

/// Deterministic 21×21 QR-like finder & data pattern for the D2/D3 showcase.
fn demo_qr_module(x: usize, y: usize) -> bool {
    let finder = |ox: usize, oy: usize| -> Option<bool> {
        if x >= ox && x < ox + 7 && y >= oy && y < oy + 7 {
            let lx = x - ox;
            let ly = y - oy;
            let border = lx == 0 || lx == 6 || ly == 0 || ly == 6;
            let core = (2..=4).contains(&lx) && (2..=4).contains(&ly);
            Some(border || core)
        } else {
            None
        }
    };
    if let Some(v) = finder(0, 0).or_else(|| finder(14, 0)).or_else(|| finder(0, 14)) {
        return v;
    }
    if x == 6 || y == 6 {
        return (x + y) % 2 == 0;
    }
    ((x * 13 + y * 7 + x * y) % 3) == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{ThemeMode, apply_theme};
    use egui::Context;

    #[test]
    fn showcase_and_all_widgets_render_without_panicking() {
        let ctx = Context::default();
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            let p = apply_theme(&ctx, mode);
            let mut flag = true;
            let mut seg = 0usize;
            let mut q = String::from("test");
            let _ = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    initial_avatar(ui, &p, 'K', p.avatar_blue, 36.0, true, Some(p.security));
                    let _ = active_row_frame(ui, &p, true, |ui| {
                        ui.label("active");
                    });
                    let _ = primary_button(ui, &p, "打开", Some(IconKind::ExternalLink));
                    let _ = secondary_button(ui, &p, "分享", Some(IconKind::Send));
                    let _ = danger_button(ui, &p, "删除", Some(IconKind::Trash));
                    let _ = security_button(ui, &p, "接听", Some(IconKind::Phone));
                    let _ = icon_action_button(ui, &p, IconKind::Copy, "复制", 32.0, false, None);
                    let _ = shortcut_pill(ui, &p, "Ctrl+C");
                    let _ = status_pill(ui, &p, p.security, "在线");
                    let _ = numeric_badge(ui, &p, 5);
                    let _ = toggle_switch(ui, &p, &mut flag);
                    let _ = segmented_control(ui, &p, &["深色", "浅色", "跟随系统"], &mut seg);
                    let _ = search_input(ui, &p, &mut q, "搜索...", Some("ESC"));
                    divider(ui, &p);
                    key_value_row(ui, &p, "延迟", "24ms", true);
                    progress_bar_thin(ui, &p, 0.5, p.primary);
                    paint_qr_matrix(ui, 120.0, 21, demo_qr_module);
                    render_design_system_showcase(ui, &p);
                });
            });
        }
    }
}
