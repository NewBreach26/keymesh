//! System font installation.
//!
//! egui's bundled fonts have no CJK glyphs, so the Simplified-Chinese UI would
//! render as tofu boxes. We load one system CJK font at startup and register
//! it as a *fallback* of **both** `Proportional` and `Monospace`, so mixed
//! Chinese + ASCII monospace labels (URLs with a Chinese site name, Tox IDs
//! next to a nickname, ...) never show missing-glyph boxes.
//!
//! Nothing here ever panics: a missing font file simply means no fallback.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use egui::{Context, FontData, FontDefinitions, FontFamily};

/// Registered name of the CJK fallback font inside `FontDefinitions`.
pub const CJK_FONT_NAME: &str = "keymesh-cjk";
/// Registered name of the system monospace font inside `FontDefinitions`.
pub const MONO_FONT_NAME: &str = "keymesh-mono";

/// A candidate font file: path plus the face index inside a `.ttc` collection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontCandidate {
    pub path: &'static str,
    pub index: u32,
}

const fn cand(path: &'static str, index: u32) -> FontCandidate {
    FontCandidate { path, index }
}

/// CJK candidates in priority order (Windows, macOS, Linux).
pub const CJK_CANDIDATES: &[FontCandidate] = &[
    // Windows
    cand(r"C:\Windows\Fonts\msyh.ttc", 0),
    cand(r"C:\Windows\Fonts\msyhbd.ttc", 0),
    cand(r"C:\Windows\Fonts\msyh.ttf", 0),
    cand(r"C:\Windows\Fonts\simsun.ttc", 0),
    cand(r"C:\Windows\Fonts\simhei.ttf", 0),
    cand(r"C:\Windows\Fonts\Deng.ttf", 0),
    // macOS
    cand("/System/Library/Fonts/PingFang.ttc", 0),
    cand("/System/Library/Fonts/STHeiti Medium.ttc", 0),
    cand("/Library/Fonts/Arial Unicode.ttf", 0),
    // Linux
    cand("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 2),
    cand("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc", 2),
    cand("/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc", 2),
    cand("/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc", 2),
    cand("/usr/share/fonts/opentype/noto/NotoSansCJKsc-Regular.otf", 0),
    cand("/usr/share/fonts/truetype/wqy/wqy-microhei.ttc", 0),
    cand("/usr/share/fonts/wenquanyi/wqy-microhei/wqy-microhei.ttc", 0),
    cand("/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc", 0),
    cand("/usr/share/fonts/wenquanyi/wqy-zenhei/wqy-zenhei.ttc", 0),
    cand("/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf", 0),
];

/// Monospace candidates in priority order.
pub const MONO_CANDIDATES: &[FontCandidate] = &[
    cand(r"C:\Windows\Fonts\consola.ttf", 0),
    cand(r"C:\Windows\Fonts\cascadiamono.ttf", 0),
    cand("/System/Library/Fonts/Menlo.ttc", 0),
    cand("/System/Library/Fonts/SFNSMono.ttf", 0),
    cand("/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf", 0),
];

/// Which system fonts were found by [`install_cjk_fonts`].
#[derive(Debug, Clone, Default)]
pub struct FontInstallReport {
    pub cjk: Option<PathBuf>,
    pub mono: Option<PathBuf>,
}

fn load_first(cands: &[FontCandidate]) -> Option<(PathBuf, FontData)> {
    for c in cands {
        let p = Path::new(c.path);
        if !p.is_file() {
            continue;
        }
        if let Ok(bytes) = std::fs::read(p) {
            if bytes.len() < 1024 {
                continue;
            }
            let mut data = FontData::from_owned(bytes);
            data.index = c.index;
            return Some((p.to_path_buf(), data));
        }
    }
    None
}

/// Pure helper (unit-testable): register the given fonts into `defs`.
///
/// * `mono` is inserted at the *front* of `Monospace` (Latin glyphs, digits).
/// * `cjk` is appended to the *end* of both `Proportional` and `Monospace`.
pub fn apply_fonts(defs: &mut FontDefinitions, cjk: Option<FontData>, mono: Option<FontData>) {
    if let Some(mono) = mono {
        defs.font_data
            .insert(MONO_FONT_NAME.to_owned(), Arc::new(mono));
        let fam = defs.families.entry(FontFamily::Monospace).or_default();
        fam.retain(|n| n != MONO_FONT_NAME);
        fam.insert(0, MONO_FONT_NAME.to_owned());
    }
    if let Some(cjk) = cjk {
        defs.font_data
            .insert(CJK_FONT_NAME.to_owned(), Arc::new(cjk));
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            let fam = defs.families.entry(family).or_default();
            fam.retain(|n| n != CJK_FONT_NAME);
            fam.push(CJK_FONT_NAME.to_owned());
        }
    }
}

/// Load the system CJK + monospace fonts and install them on `ctx`.
/// Call once at startup (before the first frame). Never panics.
pub fn install_cjk_fonts(ctx: &Context) -> FontInstallReport {
    let mut report = FontInstallReport::default();
    let cjk = load_first(CJK_CANDIDATES).map(|(p, d)| {
        report.cjk = Some(p);
        d
    });
    let mono = load_first(MONO_CANDIDATES).map(|(p, d)| {
        report.mono = Some(p);
        d
    });
    if cjk.is_none() && mono.is_none() {
        return report;
    }
    let mut defs = FontDefinitions::default();
    apply_fonts(&mut defs, cjk, mono);
    ctx.set_fonts(defs);
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cjk_is_fallback_in_both_families() {
        let mut defs = FontDefinitions::default();
        apply_fonts(
            &mut defs,
            Some(FontData::from_owned(vec![0; 8])),
            Some(FontData::from_owned(vec![0; 8])),
        );
        let prop = &defs.families[&FontFamily::Proportional];
        let mono = &defs.families[&FontFamily::Monospace];
        assert_eq!(prop.last().map(String::as_str), Some(CJK_FONT_NAME));
        assert_eq!(mono.last().map(String::as_str), Some(CJK_FONT_NAME));
        assert_eq!(mono.first().map(String::as_str), Some(MONO_FONT_NAME));
    }

    #[test]
    fn apply_is_idempotent_and_missing_fonts_are_fine() {
        let mut defs = FontDefinitions::default();
        let before = defs.families.clone();
        apply_fonts(&mut defs, None, None);
        assert_eq!(before, defs.families);
        for _ in 0..2 {
            apply_fonts(&mut defs, Some(FontData::from_owned(vec![0; 8])), None);
        }
        let n = defs.families[&FontFamily::Proportional]
            .iter()
            .filter(|n| *n == CJK_FONT_NAME)
            .count();
        assert_eq!(n, 1);
    }

    #[test]
    fn install_never_panics() {
        let ctx = Context::default();
        let _ = install_cjk_fonts(&ctx);
    }
}
