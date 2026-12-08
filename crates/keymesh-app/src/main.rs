#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Native `eframe` entrypoint for KeyMesh with `--screenshot <preset> <output_abs_path.png>` CLI mode.

use std::path::PathBuf;

use keymesh_app::app::{KeyMeshApp, ScreenshotJob};
use keymesh_app::state::{
    AppState, LayoutViewportMode, NavTab, SettingsSection, TrayPreviewVariant,
};
use keymesh_app::theme::ThemeMode;
use keymesh_net::ActiveCallViewMode;

#[derive(Debug, Clone)]
struct LaunchConfig {
    state: AppState,
    window_size: [f32; 2],
    min_size: [f32; 2],
    screenshot: Option<ScreenshotJob>,
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let cfg = parse_launch_config(&args).unwrap_or_else(|msg| {
        eprintln!("{msg}");
        std::process::exit(2);
    });

    let viewport = egui::ViewportBuilder::default()
        .with_title("KeyMesh — 密码保险库 & P2P 加密通讯")
        .with_inner_size(cfg.window_size)
        .with_min_inner_size(cfg.min_size);

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let state = cfg.state;
    let screenshot = cfg.screenshot;

    eframe::run_native(
        "KeyMesh",
        native_options,
        Box::new(move |cc| Ok(Box::new(KeyMeshApp::new(cc, state, screenshot)))),
    )
}

fn parse_launch_config(args: &[String]) -> Result<LaunchConfig, String> {
    if args.len() >= 2 && args[1] == "--screenshot" {
        if args.len() < 4 {
            return Err("Usage: keymesh-app --screenshot <preset> <output_abs_path.png>".into());
        }
        let preset = args[2].as_str();
        let output_path = PathBuf::from(&args[3]);
        return build_preset_config(preset, Some(ScreenshotJob::new(output_path)));
    }

    // Optional `--preset <name>` for interactive preview without auto-closing
    if args.len() >= 3 && args[1] == "--preset" {
        return build_preset_config(&args[2], None);
    }

    Ok(LaunchConfig {
        state: AppState::new(),
        window_size: [1280.0, 800.0],
        min_size: [820.0, 560.0],
        screenshot: None,
    })
}

fn build_preset_config(
    preset: &str,
    screenshot: Option<ScreenshotJob>,
) -> Result<LaunchConfig, String> {
    let mut state = AppState::seeded_demo();
    state.clipboard.dry_run = screenshot.is_some();

    let mut is_mobile = false;

    match preset {
        "d1-dark" => {
            state.settings.theme_mode = ThemeMode::Dark;
            state.active_tab = NavTab::Vault;
        }
        "d1-light" => {
            state.settings.theme_mode = ThemeMode::Light;
            state.active_tab = NavTab::Vault;
        }
        "d2-dark" => {
            state.settings.theme_mode = ThemeMode::Dark;
            state.active_tab = NavTab::Vault;
            state.quick_launcher_open = true;
            state.quick_launcher_query = "ali".into();
            state.quick_launcher_selected = 0;
        }
        "d2-light" => {
            state.settings.theme_mode = ThemeMode::Light;
            state.active_tab = NavTab::Vault;
            state.quick_launcher_open = true;
            state.quick_launcher_query = "ali".into();
            state.quick_launcher_selected = 0;
        }
        "d3-dark" => {
            state.settings.theme_mode = ThemeMode::Dark;
            state.active_tab = NavTab::Messenger;
        }
        "d3-light" => {
            state.settings.theme_mode = ThemeMode::Light;
            state.active_tab = NavTab::Messenger;
        }
        "d4-dark" => {
            state.settings.theme_mode = ThemeMode::Dark;
            state.active_tab = NavTab::Messenger;
            configure_demo_active_call(&mut state);
        }
        "d4-light" => {
            state.settings.theme_mode = ThemeMode::Light;
            state.active_tab = NavTab::Messenger;
            configure_demo_active_call(&mut state);
        }
        "d5-dark" => {
            state.settings.theme_mode = ThemeMode::Dark;
            state.active_tab = NavTab::Devices;
        }
        "d5-light" => {
            state.settings.theme_mode = ThemeMode::Light;
            state.active_tab = NavTab::Devices;
        }
        "d6a-dark" => {
            state.settings.theme_mode = ThemeMode::Dark;
            state.locked = true;
        }
        "d6a-light" => {
            state.settings.theme_mode = ThemeMode::Light;
            state.locked = true;
        }
        "d6b-dark" => {
            state.settings.theme_mode = ThemeMode::Dark;
            state.active_tab = NavTab::Settings;
            state.settings_section = SettingsSection::Security;
        }
        "d6b-light" => {
            state.settings.theme_mode = ThemeMode::Light;
            state.active_tab = NavTab::Settings;
            state.settings_section = SettingsSection::Security;
        }
        "tray-1" => {
            state.settings.theme_mode = ThemeMode::Dark;
            state.settings.layout_mode = LayoutViewportMode::TrayStandbyPreview;
            state.settings.tray_preview_variant = TrayPreviewVariant::IncomingCallBar;
        }
        "tray-2" => {
            state.settings.theme_mode = ThemeMode::Dark;
            state.settings.layout_mode = LayoutViewportMode::TrayStandbyPreview;
            state.settings.tray_preview_variant = TrayPreviewVariant::ContextMenuAndMiniCall;
        }
        "design-system" => {
            state.settings.theme_mode = ThemeMode::Dark;
            state.active_tab = NavTab::Settings;
            state.settings_section = SettingsSection::AboutDesignSystem;
        }
        "m1-dark" => {
            is_mobile = true;
            state.settings.theme_mode = ThemeMode::Dark;
            state.active_tab = NavTab::Vault;
            state.mobile_vault_detail_open = false;
            state.mobile_pwgen_open = false;
        }
        "m1-light" => {
            is_mobile = true;
            state.settings.theme_mode = ThemeMode::Light;
            state.active_tab = NavTab::Vault;
            state.mobile_vault_detail_open = false;
            state.mobile_pwgen_open = false;
        }
        "m2-dark" => {
            is_mobile = true;
            state.settings.theme_mode = ThemeMode::Dark;
            state.active_tab = NavTab::Vault;
            state.mobile_vault_detail_open = true;
            state.mobile_pwgen_open = true;
        }
        "m2-light" => {
            is_mobile = true;
            state.settings.theme_mode = ThemeMode::Light;
            state.active_tab = NavTab::Vault;
            state.mobile_vault_detail_open = true;
            state.mobile_pwgen_open = true;
        }
        "m3-dark" => {
            is_mobile = true;
            state.settings.theme_mode = ThemeMode::Dark;
            state.active_tab = NavTab::Messenger;
            state.mobile_chat_open = true;
        }
        "m3-light" => {
            is_mobile = true;
            state.settings.theme_mode = ThemeMode::Light;
            state.active_tab = NavTab::Messenger;
            state.mobile_chat_open = true;
        }
        "m3-list-dark" => {
            is_mobile = true;
            state.settings.theme_mode = ThemeMode::Dark;
            state.active_tab = NavTab::Messenger;
            state.mobile_chat_open = false;
        }
        "m3-list-light" => {
            is_mobile = true;
            state.settings.theme_mode = ThemeMode::Light;
            state.active_tab = NavTab::Messenger;
            state.mobile_chat_open = false;
        }
        "m4-dark" => {
            is_mobile = true;
            state.settings.theme_mode = ThemeMode::Dark;
            state.active_tab = NavTab::Messenger;
            state.mobile_chat_open = true;
            configure_demo_active_call(&mut state);
        }
        "m4-light" => {
            is_mobile = true;
            state.settings.theme_mode = ThemeMode::Light;
            state.active_tab = NavTab::Messenger;
            state.mobile_chat_open = true;
            configure_demo_active_call(&mut state);
        }
        "m5-dark" => {
            is_mobile = true;
            state.settings.theme_mode = ThemeMode::Dark;
            state.active_tab = NavTab::Devices;
        }
        "m5-light" => {
            is_mobile = true;
            state.settings.theme_mode = ThemeMode::Light;
            state.active_tab = NavTab::Devices;
        }
        other => {
            return Err(format!(
                "Unknown preset '{other}'. Expected one of: d1-dark, d1-light, d2-dark, d2-light, d3-dark, d3-light, d4-dark, d4-light, d5-dark, d5-light, d6a-dark, d6a-light, d6b-dark, d6b-light, tray-1, tray-2, design-system, m1-dark..m5-light"
            ));
        }
    }

    let (window_size, min_size) = if is_mobile {
        state.settings.layout_mode = LayoutViewportMode::MobilePreview;
        ([390.0, 844.0], [360.0, 640.0])
    } else {
        ([1280.0, 800.0], [820.0, 560.0])
    };

    Ok(LaunchConfig {
        state,
        window_size,
        min_size,
        screenshot,
    })
}

fn configure_demo_active_call(state: &mut AppState) {
    let _ = state.voice.start_outgoing("friend-chen", "陈明", '陈');
    let _ = state.voice.accept();
    state.voice.tick(8.0 * 60.0 + 24.0); // 00:08:24
    let _ = state.voice.set_view_mode(ActiveCallViewMode::FullPanel);
}
