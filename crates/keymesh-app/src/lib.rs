//! KeyMesh native egui application library.
//!
//! Modules:
//! - [`fonts`]   system CJK + monospace font installation
//! - [`theme`]   palettes, typography, radii, spacing, `apply_theme`
//! - [`icons`]   Painter-drawn 1.5px stroke vector icons
//! - [`widgets`] reusable components matching the Stitch sticker sheets
//! - [`state`]   unified application state, settings, and clipboard guard
//! - [`screens`] desktop, mobile, overlay, and system UI screens
//! - [`app`]     `eframe::App` shell, shortcuts, tray/hotkey hooks, and screenshot driver

pub mod app;
pub mod fonts;
pub mod icons;
pub mod screens;
pub mod state;
pub mod theme;
pub mod widgets;
