//! Password generator and strength estimator.

use rand::seq::SliceRandom;
use rand::Rng;
use serde::{Deserialize, Serialize};

const UPPER: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const LOWER: &[u8] = b"abcdefghijklmnopqrstuvwxyz";
const DIGITS: &[u8] = b"0123456789";
const SYMBOLS: &[u8] = b"!@#$%^&*()-_=+[]{};:,.?";

pub const MIN_LENGTH: usize = 4;
pub const MAX_LENGTH: usize = 128;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PasswordGenConfig {
    pub length: usize,
    pub uppercase: bool,
    pub lowercase: bool,
    pub digits: bool,
    pub symbols: bool,
}

impl Default for PasswordGenConfig {
    fn default() -> Self {
        Self { length: 16, uppercase: true, lowercase: true, digits: true, symbols: true }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum StrengthLevel {
    Weak,
    Medium,
    Strong,
    VeryStrong,
}

impl StrengthLevel {
    pub fn label_zh(&self) -> &'static str {
        match self {
            StrengthLevel::Weak => "弱",
            StrengthLevel::Medium => "中等",
            StrengthLevel::Strong => "强",
            StrengthLevel::VeryStrong => "极强",
        }
    }
    /// 1..=4, handy for strength bars.
    pub fn bars(&self) -> u8 {
        match self {
            StrengthLevel::Weak => 1,
            StrengthLevel::Medium => 2,
            StrengthLevel::Strong => 3,
            StrengthLevel::VeryStrong => 4,
        }
    }
}

/// Generate a password. Length is clamped to [classes.max(4), 128]; every enabled class
/// appears at least once. If no class is enabled, lowercase is used.
pub fn generate_password(cfg: &PasswordGenConfig) -> String {
    let mut classes: Vec<&[u8]> = Vec::new();
    if cfg.uppercase {
        classes.push(UPPER);
    }
    if cfg.lowercase {
        classes.push(LOWER);
    }
    if cfg.digits {
        classes.push(DIGITS);
    }
    if cfg.symbols {
        classes.push(SYMBOLS);
    }
    if classes.is_empty() {
        classes.push(LOWER);
    }
    let length = cfg.length.clamp(MIN_LENGTH.max(classes.len()), MAX_LENGTH);
    let pool: Vec<u8> = classes.iter().flat_map(|c| c.iter().copied()).collect();
    let mut rng = rand::rngs::OsRng;
    let mut out: Vec<u8> = classes.iter().map(|c| c[rng.gen_range(0..c.len())]).collect();
    while out.len() < length {
        out.push(pool[rng.gen_range(0..pool.len())]);
    }
    out.shuffle(&mut rng);
    String::from_utf8(out).expect("ascii")
}

/// Rough entropy estimate in bits (pool size ^ length, with penalties for repetition).
pub fn evaluate_entropy_bits(pw: &str) -> f64 {
    let chars: Vec<char> = pw.chars().collect();
    if chars.is_empty() {
        return 0.0;
    }
    let mut pool = 0f64;
    if chars.iter().any(|c| c.is_ascii_lowercase()) {
        pool += 26.0;
    }
    if chars.iter().any(|c| c.is_ascii_uppercase()) {
        pool += 26.0;
    }
    if chars.iter().any(|c| c.is_ascii_digit()) {
        pool += 10.0;
    }
    if chars.iter().any(|c| c.is_ascii_punctuation() || *c == ' ') {
        pool += 33.0;
    }
    if chars.iter().any(|c| !c.is_ascii()) {
        pool += 100.0;
    }
    let mut uniq = chars.clone();
    uniq.sort_unstable();
    uniq.dedup();
    // Effective length discounts repeated characters.
    let eff_len = (uniq.len() as f64) + (chars.len() - uniq.len()) as f64 * 0.25;
    eff_len * pool.max(2.0).log2()
}

pub fn evaluate_strength(pw: &str) -> StrengthLevel {
    let bits = evaluate_entropy_bits(pw);
    if bits < 40.0 {
        StrengthLevel::Weak
    } else if bits < 60.0 {
        StrengthLevel::Medium
    } else if bits < 90.0 {
        StrengthLevel::Strong
    } else {
        StrengthLevel::VeryStrong
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_hold() {
        for len in [4usize, 8, 16, 32, 64] {
            for _ in 0..50 {
                let cfg = PasswordGenConfig { length: len, uppercase: true, lowercase: true, digits: true, symbols: true };
                let p = generate_password(&cfg);
                assert_eq!(p.len(), len);
                assert!(p.chars().any(|c| c.is_ascii_uppercase()));
                assert!(p.chars().any(|c| c.is_ascii_lowercase()));
                assert!(p.chars().any(|c| c.is_ascii_digit()));
                assert!(p.bytes().any(|c| SYMBOLS.contains(&c)));
            }
        }
        let cfg = PasswordGenConfig { length: 20, uppercase: false, lowercase: false, digits: true, symbols: false };
        assert!(generate_password(&cfg).chars().all(|c| c.is_ascii_digit()));
    }

    #[test]
    fn strength_levels() {
        assert_eq!(evaluate_strength("123456"), StrengthLevel::Weak);
        assert_eq!(evaluate_strength("password"), StrengthLevel::Weak);
        assert!(evaluate_strength("Tr0ub4dor&3x") >= StrengthLevel::Medium);
        assert_eq!(evaluate_strength("kR7#vLq9!zXw2@Pm5$nBt8&Y"), StrengthLevel::VeryStrong);
        assert_eq!(StrengthLevel::Weak.label_zh(), "弱");
        assert_eq!(StrengthLevel::Medium.label_zh(), "中等");
        assert_eq!(StrengthLevel::Strong.label_zh(), "强");
        assert_eq!(StrengthLevel::VeryStrong.label_zh(), "极强");
    }
}
