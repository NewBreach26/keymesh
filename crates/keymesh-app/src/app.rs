//! Root `eframe::App` shell for KeyMesh.
//!
//! Responsibilities:
//! - One-time CJK + monospace font installation and reactive Dark/Light theme application
//! - Optional native system tray (`tray-icon` + `muda`) and `Alt+Space` global hotkey (`global-hotkey`)
//! - Global keyboard shortcuts (`Ctrl+K`, `Esc`, `F2`, `F3`, `F4`, `F5`, `Ctrl+L`)
//! - Responsive layout shell: Desktop (60px Left Icon Rail), Mobile (`390×844` + 56px Bottom Bar),
//!   Lock Screen, and Tray Standby Preview
//! - Global overlays: minimized voice call pill, incoming call notification, Quick Launcher,
//!   and bottom-right Clipboard Security Toast
//! - Zero idle CPU repaint discipline & automated `--screenshot` capture driver

use std::path::PathBuf;
use std::time::{Duration, Instant};

use egui::{
    Align, Align2, Area, CentralPanel, Color32, Context, CornerRadius, Frame, Id, Key, Layout,
    Margin, Modifiers, Order, Rect, Sense, SidePanel, Stroke, StrokeKind, TopBottomPanel, Ui, Vec2,
    ViewportCommand, pos2, vec2,
};
use global_hotkey::hotkey::{Code as HkCode, HotKey, Modifiers as HkModifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use keymesh_net::{ActiveCallViewMode, CallPhase};
use muda::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::fonts::install_cjk_fonts;
use crate::icons::{IconKind, paint_icon};
use crate::screens;
use crate::state::{AppState, LayoutViewportMode, NavTab};
use crate::theme::{ThemeMode, ThemePalette, apply_theme, radius, resolve_dark_mode, spacing, typography};
use crate::widgets::{numeric_badge, secondary_button};

/// Optional automated screenshot capture job used by `--screenshot <preset> <output.png>`.
#[derive(Debug, Clone)]
pub struct ScreenshotJob {
    pub output_path: PathBuf,
    pub frames_waited: u32,
    pub requested: bool,
    pub saved: bool,
}

impl ScreenshotJob {
    pub fn new(output_path: PathBuf) -> Self {
        Self {
            output_path,
            frames_waited: 0,
            requested: false,
            saved: false,
        }
    }
}

#[derive(Debug, Clone, Default)]
struct TrayMenuIds {
    open_main: Option<MenuId>,
    quick_launcher: Option<MenuId>,
    lock_now: Option<MenuId>,
    quit: Option<MenuId>,
}

/// Top-level KeyMesh `eframe::App`.
pub struct KeyMeshApp {
    pub state: AppState,
    fonts_installed: bool,
    last_theme_key: Option<(ThemeMode, bool)>,
    palette: ThemePalette,
    last_frame: Instant,
    screenshot_job: Option<ScreenshotJob>,

    // Native OS integrations (skipped in screenshot mode so CLI exits cleanly)
    _tray_icon: Option<TrayIcon>,
    tray_menu_ids: TrayMenuIds,
    _hotkey_manager: Option<GlobalHotKeyManager>,
    quick_launcher_hotkey_id: Option<u32>,
}

impl KeyMeshApp {
    /// Create the application shell. When `screenshot_job` is `Some(_)`, tray icon and global
    /// hotkey registration are skipped so headless/CLI capture exits cleanly.
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        state: AppState,
        screenshot_job: Option<ScreenshotJob>,
    ) -> Self {
        install_cjk_fonts(&cc.egui_ctx);
        let is_dark = resolve_dark_mode(&cc.egui_ctx, state.settings.theme_mode);
        let palette = apply_theme(&cc.egui_ctx, state.settings.theme_mode);

        let mut app = Self {
            state,
            fonts_installed: true,
            last_theme_key: Some((palette_mode_key(is_dark), is_dark)),
            palette,
            last_frame: Instant::now(),
            screenshot_job,
            _tray_icon: None,
            tray_menu_ids: TrayMenuIds::default(),
            _hotkey_manager: None,
            quick_launcher_hotkey_id: None,
        };
        app.last_theme_key = Some((app.state.settings.theme_mode, is_dark));

        if app.screenshot_job.is_none() {
            app.init_native_integrations(&cc.egui_ctx);
        }

        app
    }

    fn init_native_integrations(&mut self, ctx: &Context) {
        // 1. Optional global hotkey: Alt + Space -> toggle Quick Launcher
        if let Ok(manager) = GlobalHotKeyManager::new() {
            let hotkey = HotKey::new(Some(HkModifiers::ALT), HkCode::Space);
            if manager.register(hotkey).is_ok() {
                self.quick_launcher_hotkey_id = Some(hotkey.id());
                self._hotkey_manager = Some(manager);
            }
        }

        // 2. Optional system tray icon + context menu
        let menu = Menu::new();
        let item_open = MenuItem::new("打开 KeyMesh 主窗口", true, None);
        let item_launcher = MenuItem::new("快速启动器 (Alt+Space)", true, None);
        let item_lock = MenuItem::new("立即锁定保险库", true, None);
        let item_quit = MenuItem::new("退出 KeyMesh", true, None);

        self.tray_menu_ids = TrayMenuIds {
            open_main: Some(item_open.id().clone()),
            quick_launcher: Some(item_launcher.id().clone()),
            lock_now: Some(item_lock.id().clone()),
            quit: Some(item_quit.id().clone()),
        };

        let _ = menu.append(&item_open);
        let _ = menu.append(&item_launcher);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&item_lock);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&item_quit);

        if let Some(icon) = build_tray_rgba_icon() {
            if let Ok(tray) = TrayIconBuilder::new()
                .with_tooltip("KeyMesh — 密码库与 P2P 加密通讯")
                .with_menu(Box::new(menu))
                .with_icon(icon)
                .build()
            {
                self._tray_icon = Some(tray);
            }
        }

        // Wake egui on tray/menu/hotkey events? We poll via try_recv() whenever active, and we
        // avoid overriding global handlers so try_recv() stays fed.
        let _ = ctx;
    }

    fn poll_native_events(&mut self, ctx: &Context) {
        if self.screenshot_job.is_some() {
            return;
        }

        while let Ok(ev) = GlobalHotKeyEvent::receiver().try_recv() {
            if ev.state == HotKeyState::Pressed
                && Some(ev.id) == self.quick_launcher_hotkey_id
                && !self.state.locked
            {
                self.state.quick_launcher_open = !self.state.quick_launcher_open;
                self.state.quick_launcher_selected = 0;
                ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(ViewportCommand::Focus);
            }
        }

        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            if Some(&ev.id) == self.tray_menu_ids.open_main.as_ref() {
                ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(ViewportCommand::Focus);
            } else if Some(&ev.id) == self.tray_menu_ids.quick_launcher.as_ref() {
                if !self.state.locked {
                    self.state.quick_launcher_open = true;
                    self.state.quick_launcher_selected = 0;
                }
                ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(ViewportCommand::Focus);
            } else if Some(&ev.id) == self.tray_menu_ids.lock_now.as_ref() {
                self.state.lock_now();
            } else if Some(&ev.id) == self.tray_menu_ids.quit.as_ref() {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }

        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = ev
            {
                ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(ViewportCommand::Focus);
            }
        }
    }

    fn ensure_theme(&mut self, ctx: &Context) {
        if !self.fonts_installed {
            install_cjk_fonts(ctx);
            self.fonts_installed = true;
        }
        let mode = self.state.settings.theme_mode;
        let is_dark = resolve_dark_mode(ctx, mode);
        let key = (mode, is_dark);
        if self.last_theme_key != Some(key) {
            self.palette = apply_theme(ctx, mode);
            self.last_theme_key = Some(key);
        }
    }

    fn handle_shortcuts(&mut self, ctx: &Context) {
        if self.screenshot_job.is_some() {
            return;
        }

        let (ctrl_k, ctrl_l, esc, f2, f3, f4, f5) = ctx.input_mut(|i| {
            let ctrl_k = i.consume_key(Modifiers::COMMAND, Key::K);
            let ctrl_l = i.consume_key(Modifiers::COMMAND, Key::L);
            let esc = i.consume_key(Modifiers::NONE, Key::Escape);
            let f2 = i.consume_key(Modifiers::NONE, Key::F2);
            let f3 = i.consume_key(Modifiers::NONE, Key::F3);
            let f4 = i.consume_key(Modifiers::NONE, Key::F4);
            let f5 = i.consume_key(Modifiers::NONE, Key::F5);
            (ctrl_k, ctrl_l, esc, f2, f3, f4, f5)
        });

        if f2 {
            self.state.toggle_theme();
        }
        if f3 {
            self.state.settings.layout_mode = self.state.settings.layout_mode.cycle();
            let label = self.state.settings.layout_mode.label_zh();
            self.state.show_toast(format!("已切换至 {}", label));
        }
        if f4 {
            self.state.settings.layout_mode =
                if self.state.settings.layout_mode == LayoutViewportMode::TrayStandbyPreview {
                    LayoutViewportMode::Desktop
                } else {
                    LayoutViewportMode::TrayStandbyPreview
                };
        }
        if ctrl_l && !self.state.locked {
            self.state.lock_now();
        }
        if !self.state.locked {
            if ctrl_k {
                self.state.quick_launcher_open = !self.state.quick_launcher_open;
                self.state.quick_launcher_selected = 0;
            }
            if esc {
                self.state.close_transient_overlays();
            }
            if f5 {
                if self.state.voice.is_idle() {
                    let _ = self.state.voice.simulate_incoming();
                } else {
                    self.state.show_toast("当前已有通话进行中");
                }
            }
        }
    }

    fn handle_screenshot_events(&mut self, ctx: &Context) {
        let Some(job) = self.screenshot_job.as_mut() else {
            return;
        };

        // Check for completed screenshot payload in egui input events
        let captured = ctx.input(|i| {
            i.events.iter().find_map(|ev| match ev {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });

        if let Some(color_image) = captured {
            let [w, h] = color_image.size;
            let mut rgba = Vec::with_capacity(w * h * 4);
            for c in &color_image.pixels {
                rgba.extend_from_slice(&c.to_array());
            }
            if let Some(parent) = job.output_path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Some(img) = image::RgbaImage::from_raw(w as u32, h as u32, rgba) {
                if let Err(err) = img.save(&job.output_path) {
                    eprintln!("Failed to save screenshot {:?}: {err}", job.output_path);
                }
            }
            job.saved = true;
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }

        job.frames_waited += 1;
        if job.frames_waited >= 4 && !job.requested {
            job.requested = true;
            ctx.send_viewport_cmd(ViewportCommand::Screenshot(egui::UserData::default()));
        }
        ctx.request_repaint();
    }

    fn render_desktop_shell(&mut self, ctx: &Context, palette: &ThemePalette) {
        let unread_count = self.state.messenger.total_unread();
        let p2p_enabled = self.state.identity.p2p_enabled;
        let full_call_active = is_full_call_panel(&self.state.voice.phase);

        SidePanel::left("keymesh_nav_rail")
            .exact_width(spacing::NAV_RAIL_WIDTH)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(palette.sidebar)
                    .stroke(Stroke::NONE)
                    .inner_margin(Margin::ZERO),
            )
            .show(ctx, |ui| {
                // Crisp 1px right border
                let rail_rect = ui.max_rect();
                ui.painter().line_segment(
                    [
                        pos2(rail_rect.right() - 0.5, rail_rect.top()),
                        pos2(rail_rect.right() - 0.5, rail_rect.bottom()),
                    ],
                    palette.stroke_subtle(),
                );

                ui.with_layout(Layout::top_down(Align::Center), |ui| {
                    ui.add_space(14.0);

                    // Top brand emblem (ShieldCheck)
                    let (logo_rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                    ui.painter().rect(
                        logo_rect,
                        radius::md(),
                        palette.tint(palette.primary, if palette.is_dark { 36 } else { 26 }),
                        Stroke::new(1.0, palette.tint(palette.primary, 110)),
                        StrokeKind::Inside,
                    );
                    paint_icon(
                        ui.painter(),
                        Rect::from_center_size(logo_rect.center(), Vec2::splat(20.0)),
                        IconKind::ShieldCheck,
                        palette.primary,
                    );

                    ui.add_space(16.0);

                    // 4 primary navigation icons
                    for tab in NavTab::ALL {
                        let active = !full_call_active && self.state.active_tab == tab;
                        let icon = nav_tab_icon(tab);
                        let badge = if tab == NavTab::Messenger && unread_count > 0 {
                            Some(unread_count)
                        } else {
                            None
                        };
                        if desktop_rail_item(ui, palette, icon, tab.label_zh(), active, badge)
                            .clicked()
                        {
                            self.state.active_tab = tab;
                            if matches!(
                                self.state.voice.phase,
                                CallPhase::Active {
                                    view_mode: ActiveCallViewMode::FullPanel,
                                    ..
                                }
                            ) {
                                let _ = self
                                    .state
                                    .voice
                                    .set_view_mode(ActiveCallViewMode::MinimizedTopPill);
                            }
                        }
                        ui.add_space(6.0);
                    }
                });

                // Bottom P2P indicator + Lock button
                ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                    ui.add_space(12.0);

                    // Lock button
                    let lock_resp =
                        desktop_rail_action(ui, palette, IconKind::Lock, "立即锁定 (Ctrl+L)");
                    if lock_resp.clicked() {
                        self.state.lock_now();
                    }

                    ui.add_space(10.0);

                    // P2P status dot + caption
                    let dot_color = if p2p_enabled {
                        palette.security
                    } else {
                        palette.text_muted
                    };
                    ui.vertical_centered(|ui| {
                        let (dot_rect, resp) =
                            ui.allocate_exact_size(vec2(36.0, 26.0), Sense::hover());
                        let cx = dot_rect.center().x;
                        ui.painter()
                            .circle_filled(pos2(cx, dot_rect.top() + 6.0), 3.5, dot_color);
                        ui.painter().text(
                            pos2(cx, dot_rect.bottom() - 6.0),
                            Align2::CENTER_CENTER,
                            "P2P",
                            typography::font_mono_sm(),
                            if p2p_enabled {
                                palette.security
                            } else {
                                palette.text_muted
                            },
                        );
                        resp.on_hover_text(if p2p_enabled {
                            "P2P 节点已连接"
                        } else {
                            "P2P 离线模式"
                        });
                    });
                });
            });

        CentralPanel::default()
            .frame(Frame::new().fill(palette.canvas).inner_margin(Margin::ZERO))
            .show(ctx, |ui| {
                if full_call_active {
                    screens::voice::show_call_panel(ui, &mut self.state, palette);
                } else {
                    match self.state.active_tab {
                        NavTab::Vault => screens::vault::show_desktop(ui, &mut self.state, palette),
                        NavTab::Messenger => {
                            screens::messenger::show_desktop(ui, &mut self.state, palette)
                        }
                        NavTab::Devices => {
                            screens::devices::show_desktop(ui, &mut self.state, palette)
                        }
                        NavTab::Settings => {
                            screens::system::show_settings(ui, &mut self.state, palette)
                        }
                    }
                }
            });
    }

    fn render_mobile_shell(&mut self, ctx: &Context, palette: &ThemePalette, embedded_preview: bool) {
        if embedded_preview {
            CentralPanel::default()
                .frame(Frame::new().fill(palette.canvas).inner_margin(Margin::same(16)))
                .show(ctx, |ui| {
                    let avail = ui.available_size();
                    let phone_w = 390.0_f32.min(avail.x);
                    let phone_h = 844.0_f32.min(avail.y);

                    ui.centered_and_justified(|ui| {
                        Frame::new()
                            .fill(palette.canvas)
                            .stroke(palette.stroke_strong())
                            .corner_radius(radius::lg())
                            .inner_margin(Margin::ZERO)
                            .show(ui, |ui| {
                                ui.set_min_size(vec2(phone_w, phone_h));
                                ui.set_max_size(vec2(phone_w, phone_h));
                                self.render_mobile_interior(ui, palette, phone_w, phone_h);
                            });
                    });
                });
        } else {
            // Native mobile viewport (e.g. 390x844 preset window or narrow desktop window)
            let full_call = !self.state.voice.is_idle()
                && !matches!(
                    self.state.voice.phase,
                    CallPhase::Active {
                        view_mode: ActiveCallViewMode::MinimizedTopPill,
                        ..
                    }
                );

            if !full_call {
                TopBottomPanel::bottom("keymesh_mobile_bottom_bar")
                    .exact_height(56.0)
                    .frame(
                        Frame::new()
                            .fill(palette.sidebar)
                            .stroke(Stroke::NONE)
                            .inner_margin(Margin::ZERO),
                    )
                    .show(ctx, |ui| {
                        self.render_mobile_bottom_nav(ui, palette);
                    });
            }

            CentralPanel::default()
                .frame(Frame::new().fill(palette.canvas).inner_margin(Margin::ZERO))
                .show(ctx, |ui| {
                    if full_call {
                        screens::voice::show_mobile_call(ui, &mut self.state, palette);
                    } else {
                        self.render_mobile_active_tab(ui, palette);
                    }
                });
        }
    }

    fn render_mobile_interior(
        &mut self,
        ui: &mut Ui,
        palette: &ThemePalette,
        phone_w: f32,
        phone_h: f32,
    ) {
        let full_call = !self.state.voice.is_idle()
            && !matches!(
                self.state.voice.phase,
                CallPhase::Active {
                    view_mode: ActiveCallViewMode::MinimizedTopPill,
                    ..
                }
            );

        if full_call {
            ui.allocate_ui_with_layout(
                vec2(phone_w, phone_h),
                Layout::top_down(Align::LEFT),
                |ui| {
                    screens::voice::show_mobile_call(ui, &mut self.state, palette);
                },
            );
            return;
        }

        let nav_h = 56.0;
        let content_h = (phone_h - nav_h).max(120.0);

        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.allocate_ui_with_layout(
            vec2(phone_w, content_h),
            Layout::top_down(Align::LEFT),
            |ui| {
                ui.set_min_size(vec2(phone_w, content_h));
                ui.set_max_size(vec2(phone_w, content_h));
                self.render_mobile_active_tab(ui, palette);
            },
        );

        Frame::new()
            .fill(palette.sidebar)
            .stroke(Stroke::NONE)
            .inner_margin(Margin::ZERO)
            .show(ui, |ui| {
                ui.set_min_size(vec2(phone_w, nav_h));
                ui.set_max_size(vec2(phone_w, nav_h));
                self.render_mobile_bottom_nav(ui, palette);
            });
    }

    fn render_mobile_active_tab(&mut self, ui: &mut Ui, palette: &ThemePalette) {
        match self.state.active_tab {
            NavTab::Vault => screens::vault::show_mobile(ui, &mut self.state, palette),
            NavTab::Messenger => screens::messenger::show_mobile(ui, &mut self.state, palette),
            NavTab::Devices => screens::devices::show_mobile(ui, &mut self.state, palette),
            NavTab::Settings => screens::system::show_settings(ui, &mut self.state, palette),
        }
    }

    fn render_mobile_bottom_nav(&mut self, ui: &mut Ui, palette: &ThemePalette) {
        let bar_rect = ui.max_rect();
        ui.painter().line_segment(
            [
                pos2(bar_rect.left(), bar_rect.top() + 0.5),
                pos2(bar_rect.right(), bar_rect.top() + 0.5),
            ],
            palette.stroke_subtle(),
        );

        let unread = self.state.messenger.total_unread();
        let tab_w = (bar_rect.width() / 4.0).max(60.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            for tab in NavTab::ALL {
                let active = self.state.active_tab == tab;
                let (rect, resp) = ui.allocate_exact_size(vec2(tab_w, 56.0), Sense::click());
                if ui.is_rect_visible(rect) {
                    let fg = if active {
                        palette.primary
                    } else if resp.hovered() {
                        palette.text_primary
                    } else {
                        palette.text_muted
                    };

                    if active {
                        let indicator = Rect::from_min_max(
                            pos2(rect.center().x - 16.0, rect.top() + 1.0),
                            pos2(rect.center().x + 16.0, rect.top() + 3.0),
                        );
                        ui.painter()
                            .rect_filled(indicator, CornerRadius::same(1), palette.primary);
                    }

                    let icon_center = pos2(rect.center().x, rect.top() + 20.0);
                    paint_icon(
                        ui.painter(),
                        Rect::from_center_size(icon_center, Vec2::splat(18.0)),
                        nav_tab_icon(tab),
                        fg,
                    );

                    if tab == NavTab::Messenger && unread > 0 {
                        let badge_text = if unread > 99 {
                            "99+".to_owned()
                        } else {
                            unread.to_string()
                        };
                        let badge_center = pos2(icon_center.x + 13.0, icon_center.y - 7.0);
                        let badge_rect =
                            Rect::from_center_size(badge_center, vec2(16.0, 14.0));
                        ui.painter()
                            .rect_filled(badge_rect, radius::pill(), palette.danger);
                        ui.painter().text(
                            badge_rect.center(),
                            Align2::CENTER_CENTER,
                            badge_text,
                            typography::font_caption(),
                            palette.on_accent,
                        );
                    }

                    ui.painter().text(
                        pos2(rect.center().x, rect.bottom() - 12.0),
                        Align2::CENTER_CENTER,
                        tab.label_zh(),
                        typography::font_label_sm(),
                        fg,
                    );
                }

                if resp.clicked() {
                    self.state.active_tab = tab;
                }
            }
        });
    }

    fn render_global_overlays(&mut self, ctx: &Context, palette: &ThemePalette, is_mobile: bool) {
        screens::voice::show_top_minimized_pill(ctx, &mut self.state, palette);
        screens::voice::show_incoming_overlay(ctx, &mut self.state, palette);
        screens::launcher::show_overlay(ctx, &mut self.state, palette);

        // Bottom-right Clipboard Security Toast + optional general status toast
        let bottom_offset = if is_mobile { -68.0 } else { -16.0 };
        let countdown = self.state.clipboard.active_countdown_secs();
        let status_msg = self.state.status_toast.as_ref().map(|(m, _)| m.clone());

        if countdown.is_some() || status_msg.is_some() {
            Area::new(Id::new("keymesh_bottom_right_toasts"))
                .order(Order::Foreground)
                .anchor(Align2::RIGHT_BOTTOM, vec2(-16.0, bottom_offset))
                .show(ctx, |ui| {
                    ui.with_layout(Layout::bottom_up(Align::Max), |ui| {
                        if let Some(secs) = countdown {
                            let label = if self.state.clipboard.last_label.is_empty() {
                                "已复制密码".to_owned()
                            } else {
                                self.state.clipboard.last_label.clone()
                            };
                            let inner = Frame::new()
                                .fill(palette.surface)
                                .stroke(Stroke::new(1.0, palette.security))
                                .corner_radius(radius::md())
                                .inner_margin(Margin::symmetric(12, 8))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let (icon_rect, _) = ui.allocate_exact_size(
                                            Vec2::splat(16.0),
                                            Sense::hover(),
                                        );
                                        paint_icon(
                                            ui.painter(),
                                            icon_rect,
                                            IconKind::ShieldCheck,
                                            palette.security,
                                        );
                                        ui.label(
                                            typography::body(format!(
                                                "{} · {}s 后自动清空剪贴板",
                                                label, secs
                                            ))
                                            .color(palette.text_primary),
                                        );
                                        ui.add_space(4.0);
                                        if secondary_button(ui, palette, "立即清空", None).clicked()
                                        {
                                            self.state.clipboard.clear_now();
                                        }
                                    });
                                });
                            // Crisp 2px security left accent bar
                            let r = inner.response.rect;
                            let bar = Rect::from_min_max(
                                pos2(r.left() + 1.0, r.top() + 4.0),
                                pos2(r.left() + 3.0, r.bottom() - 4.0),
                            );
                            ui.painter()
                                .rect_filled(bar, CornerRadius::same(1), palette.security);
                        }

                        if let Some(msg) = status_msg {
                            Frame::new()
                                .fill(palette.surface)
                                .stroke(palette.stroke_strong())
                                .corner_radius(radius::md())
                                .inner_margin(Margin::symmetric(12, 8))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let (icon_rect, _) = ui.allocate_exact_size(
                                            Vec2::splat(14.0),
                                            Sense::hover(),
                                        );
                                        paint_icon(
                                            ui.painter(),
                                            icon_rect,
                                            IconKind::Info,
                                            palette.primary,
                                        );
                                        ui.label(
                                            typography::body(msg).color(palette.text_primary),
                                        );
                                    });
                                });
                        }
                    });
                });
        }
    }
}

impl eframe::App for KeyMeshApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32().clamp(0.0, 0.25);
        self.last_frame = now;

        self.poll_native_events(ctx);
        self.handle_shortcuts(ctx);
        self.ensure_theme(ctx);

        // Advance active timers only in interactive mode (freeze deterministic presets in screenshot mode)
        let needs_repaint = if self.screenshot_job.is_none() {
            self.state.tick(dt)
        } else {
            false
        };

        let palette = self.palette;
        let viewport_width = ctx.content_rect().width();

        if self.state.locked {
            CentralPanel::default()
                .frame(Frame::new().fill(palette.canvas).inner_margin(Margin::ZERO))
                .show(ctx, |ui| {
                    screens::system::show_lock_screen(ui, &mut self.state, &palette);
                });
        } else if self.state.settings.layout_mode == LayoutViewportMode::TrayStandbyPreview {
            CentralPanel::default()
                .frame(Frame::new().fill(palette.canvas).inner_margin(Margin::ZERO))
                .show(ctx, |ui| {
                    screens::system::show_tray_standby_preview(ui, &mut self.state, &palette);
                });
        } else {
            let narrow = viewport_width < 680.0;
            let mobile_mode = self.state.settings.layout_mode == LayoutViewportMode::MobilePreview;
            if mobile_mode || narrow {
                let embedded_preview = mobile_mode && viewport_width > 430.0;
                self.render_mobile_shell(ctx, &palette, embedded_preview);
                self.render_global_overlays(ctx, &palette, true);
            } else {
                self.render_desktop_shell(ctx, &palette);
                self.render_global_overlays(ctx, &palette, false);
            }
        }

        // Zero idle CPU: only request scheduled repaint when an active countdown/call/sync/toast runs
        if needs_repaint {
            ctx.request_repaint_after(Duration::from_millis(250));
        }

        self.handle_screenshot_events(ctx);
    }
}

fn is_full_call_panel(phase: &CallPhase) -> bool {
    matches!(
        phase,
        CallPhase::Outgoing { .. }
            | CallPhase::Active {
                view_mode: ActiveCallViewMode::FullPanel,
                ..
            }
    )
}

fn nav_tab_icon(tab: NavTab) -> IconKind {
    match tab {
        NavTab::Vault => IconKind::KeyRound,
        NavTab::Messenger => IconKind::MessageSquareLock,
        NavTab::Devices => IconKind::LaptopMinimal,
        NavTab::Settings => IconKind::Settings,
    }
}

fn palette_mode_key(is_dark: bool) -> ThemeMode {
    if is_dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    }
}

/// Renders one 60×44 desktop navigation rail item with a crisp 2px blue left bar when active.
fn desktop_rail_item(
    ui: &mut Ui,
    palette: &ThemePalette,
    icon: IconKind,
    tooltip: &str,
    active: bool,
    badge: Option<u32>,
) -> egui::Response {
    let (row_rect, resp) = ui.allocate_exact_size(vec2(spacing::NAV_RAIL_WIDTH, 42.0), Sense::click());
    if ui.is_rect_visible(row_rect) {
        let btn_rect = Rect::from_center_size(row_rect.center(), Vec2::splat(38.0));
        let bg = if active {
            palette.surface_active
        } else if resp.hovered() {
            palette.surface_hover
        } else {
            Color32::TRANSPARENT
        };
        if bg != Color32::TRANSPARENT {
            ui.painter().rect_filled(btn_rect, radius::md(), bg);
        }

        if active {
            let accent = Rect::from_min_max(
                pos2(row_rect.left(), row_rect.top() + 8.0),
                pos2(row_rect.left() + 2.5, row_rect.bottom() - 8.0),
            );
            ui.painter()
                .rect_filled(accent, CornerRadius::same(1), palette.primary);
        }

        let icon_color = if active {
            palette.primary
        } else if resp.hovered() {
            palette.text_primary
        } else {
            palette.text_secondary
        };
        paint_icon(
            ui.painter(),
            Rect::from_center_size(btn_rect.center(), Vec2::splat(20.0)),
            icon,
            icon_color,
        );

        if let Some(count) = badge {
            let badge_pos = pos2(btn_rect.right() - 10.0, btn_rect.top() + 2.0);
            let mut child = ui.new_child(
                egui::UiBuilder::new().max_rect(Rect::from_min_size(badge_pos, vec2(24.0, 16.0))),
            );
            numeric_badge(&mut child, palette, count);
        }
    }
    resp.on_hover_text(tooltip)
}

fn desktop_rail_action(
    ui: &mut Ui,
    palette: &ThemePalette,
    icon: IconKind,
    tooltip: &str,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let bg = if resp.hovered() {
            palette.surface_hover
        } else {
            Color32::TRANSPARENT
        };
        if bg != Color32::TRANSPARENT {
            ui.painter().rect_filled(rect, radius::md(), bg);
        }
        let fg = if resp.hovered() {
            palette.text_primary
        } else {
            palette.text_secondary
        };
        paint_icon(
            ui.painter(),
            Rect::from_center_size(rect.center(), Vec2::splat(18.0)),
            icon,
            fg,
        );
    }
    resp.on_hover_text(tooltip)
}

/// Generate a crisp 32×32 RGBA tray icon (KeyMesh blue rounded square with shield center).
fn build_tray_rgba_icon() -> Option<tray_icon::Icon> {
    const W: u32 = 32;
    const H: u32 = 32;
    let mut rgba = vec![0u8; (W * H * 4) as usize];

    for y in 0..H {
        for x in 0..W {
            let idx = ((y * W + x) * 4) as usize;
            let dx = (x as f32 - 15.5).abs();
            let dy = (y as f32 - 15.5).abs();
            let in_rounded = dx <= 13.0 && dy <= 13.0 && (dx <= 9.0 || dy <= 9.0 || (dx - 9.0).hypot(dy - 9.0) <= 4.0);
            if !in_rounded {
                continue;
            }
            // Inner shield diamond/check silhouette
            let in_shield = dx <= 7.0 && y >= 7 && y <= 24 && (y <= 17 || dx <= (24.0 - y as f32));
            let (r, g, b, a) = if in_shield {
                (0xFF, 0xFF, 0xFF, 0xFF)
            } else {
                (0x3B, 0x82, 0xF6, 0xFF)
            };
            rgba[idx] = r;
            rgba[idx + 1] = g;
            rgba[idx + 2] = b;
            rgba[idx + 3] = a;
        }
    }

    tray_icon::Icon::from_rgba(rgba, W, H).ok()
}
