//! Pure-Rust ISO/IEC 18004 QR Code generator (byte mode, versions 1..=6, EC level M or L).

const POLY: u16 = 0x11D;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EcLevel {
    L,
    M,
}

impl EcLevel {
    fn format_bits(self) -> u32 {
        match self {
            EcLevel::L => 1,
            EcLevel::M => 0,
        }
    }
}

/// (data codewords total, ec codewords per block, number of blocks) for versions 1..=6.
fn ec_params(version: usize, ecl: EcLevel) -> (usize, usize, usize) {
    match (ecl, version) {
        (EcLevel::L, 1) => (19, 7, 1),
        (EcLevel::L, 2) => (34, 10, 1),
        (EcLevel::L, 3) => (55, 15, 1),
        (EcLevel::L, 4) => (80, 20, 1),
        (EcLevel::L, 5) => (108, 26, 1),
        (EcLevel::L, 6) => (136, 18, 2),
        (EcLevel::M, 1) => (16, 10, 1),
        (EcLevel::M, 2) => (28, 16, 1),
        (EcLevel::M, 3) => (44, 26, 1),
        (EcLevel::M, 4) => (64, 18, 2),
        (EcLevel::M, 5) => (86, 24, 2),
        (EcLevel::M, 6) => (108, 16, 4),
        _ => unreachable!("version out of range"),
    }
}

const TOTAL_CODEWORDS: [usize; 7] = [0, 26, 44, 70, 100, 134, 172];
const MAX_VERSION: usize = 6;

// ---------- GF(256) / Reed-Solomon ----------

fn gf_mul(x: u8, y: u8) -> u8 {
    let mut z: u16 = 0;
    for i in (0..8).rev() {
        z = (z << 1) ^ ((z >> 7) * POLY);
        z ^= ((y as u16 >> i) & 1) * x as u16;
    }
    z as u8
}

fn rs_divisor(degree: usize) -> Vec<u8> {
    let mut result = vec![0u8; degree];
    result[degree - 1] = 1;
    let mut root = 1u8;
    for _ in 0..degree {
        for j in 0..degree {
            result[j] = gf_mul(result[j], root);
            if j + 1 < degree {
                result[j] ^= result[j + 1];
            }
        }
        root = gf_mul(root, 2);
    }
    result
}

/// Reed-Solomon remainder (the EC codewords) of `data` for `degree` check symbols.
pub(crate) fn rs_remainder(data: &[u8], degree: usize) -> Vec<u8> {
    let divisor = rs_divisor(degree);
    let mut result = vec![0u8; degree];
    for &b in data {
        let factor = b ^ result.remove(0);
        result.push(0);
        for (r, &d) in result.iter_mut().zip(divisor.iter()) {
            *r ^= gf_mul(d, factor);
        }
    }
    result
}

// ---------- Matrix ----------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrMatrix {
    pub size: usize,
    /// Row-major, `modules[y * size + x]`; `true` = dark.
    pub modules: Vec<bool>,
}

impl QrMatrix {
    /// Encode UTF-8 text in byte mode using the smallest version (1..=6); EC level M is
    /// preferred, falling back to L when needed. Panics never; payloads that do not fit
    /// even at version 6-L (134 bytes) are truncated at a char boundary.
    pub fn encode_payload(text: &str) -> QrMatrix {
        let mut bytes = text.as_bytes();
        let cap = ec_params(MAX_VERSION, EcLevel::L).0 - 2;
        if bytes.len() > cap {
            let mut end = cap;
            while end > 0 && !text.is_char_boundary(end) {
                end -= 1;
            }
            bytes = &text.as_bytes()[..end];
        }
        for ecl in [EcLevel::M, EcLevel::L] {
            for version in 1..=MAX_VERSION {
                if bytes.len() + 2 <= ec_params(version, ecl).0 {
                    return Self::encode_bytes(bytes, version, ecl);
                }
            }
        }
        unreachable!()
    }

    /// Encode raw bytes at an explicit version/level (must fit).
    pub fn encode_bytes(data: &[u8], version: usize, ecl: EcLevel) -> QrMatrix {
        assert!((1..=MAX_VERSION).contains(&version));
        let (data_cw, ec_len, blocks) = ec_params(version, ecl);
        assert!(data.len() + 2 <= data_cw, "payload too large for version");

        // Bit stream: mode 0100, 8-bit count, data, terminator, pad.
        let mut bits: Vec<bool> = Vec::new();
        push_bits(&mut bits, 0b0100, 4);
        push_bits(&mut bits, data.len() as u32, 8);
        for &b in data {
            push_bits(&mut bits, b as u32, 8);
        }
        let cap_bits = data_cw * 8;
        let term = (cap_bits - bits.len()).min(4);
        push_bits(&mut bits, 0, term);
        while bits.len() % 8 != 0 {
            bits.push(false);
        }
        let mut codewords: Vec<u8> = bits
            .chunks(8)
            .map(|c| c.iter().fold(0u8, |a, &b| (a << 1) | b as u8))
            .collect();
        let mut pad = 0xECu8;
        while codewords.len() < data_cw {
            codewords.push(pad);
            pad = if pad == 0xEC { 0x11 } else { 0xEC };
        }

        // Split into blocks (all equal length for versions 1..=6 at L/M), RS, interleave.
        let per_block = data_cw / blocks;
        debug_assert_eq!(per_block * blocks, data_cw);
        let data_blocks: Vec<&[u8]> = codewords.chunks(per_block).collect();
        let ec_blocks: Vec<Vec<u8>> = data_blocks.iter().map(|b| rs_remainder(b, ec_len)).collect();
        let mut all: Vec<u8> = Vec::with_capacity(TOTAL_CODEWORDS[version]);
        for i in 0..per_block {
            for b in &data_blocks {
                all.push(b[i]);
            }
        }
        for i in 0..ec_len {
            for b in &ec_blocks {
                all.push(b[i]);
            }
        }
        debug_assert_eq!(all.len(), TOTAL_CODEWORDS[version]);

        // Build the matrix.
        let size = 17 + 4 * version;
        let mut m = Builder::new(version);
        m.draw_function_patterns(ecl, 0);
        m.draw_codewords(&all);

        let mut best_mask = 0;
        let mut best_pen = u32::MAX;
        for mask in 0..8 {
            m.apply_mask(mask);
            m.draw_format_bits(ecl, mask);
            let pen = m.penalty();
            if pen < best_pen {
                best_pen = pen;
                best_mask = mask;
            }
            m.apply_mask(mask); // undo (xor)
        }
        m.apply_mask(best_mask);
        m.draw_format_bits(ecl, best_mask);
        QrMatrix { size, modules: m.modules }
    }

    pub fn get(&self, x: usize, y: usize) -> bool {
        x < self.size && y < self.size && self.modules[y * self.size + x]
    }

    /// QR version (1..=6), derived from the size.
    pub fn version(&self) -> usize {
        (self.size - 17) / 4
    }
}

fn push_bits(v: &mut Vec<bool>, val: u32, n: usize) {
    for i in (0..n).rev() {
        v.push((val >> i) & 1 == 1);
    }
}

pub(crate) struct Builder {
    size: usize,
    version: usize,
    pub(crate) modules: Vec<bool>,
    pub(crate) is_func: Vec<bool>,
}

impl Builder {
    pub(crate) fn new(version: usize) -> Self {
        let size = 17 + 4 * version;
        Builder { size, version, modules: vec![false; size * size], is_func: vec![false; size * size] }
    }

    fn set_func(&mut self, x: usize, y: usize, dark: bool) {
        self.modules[y * self.size + x] = dark;
        self.is_func[y * self.size + x] = true;
    }

    pub(crate) fn draw_function_patterns(&mut self, ecl: EcLevel, mask: u32) {
        let size = self.size;
        for i in 0..size {
            self.set_func(6, i, i % 2 == 0);
            self.set_func(i, 6, i % 2 == 0);
        }
        self.draw_finder(3, 3);
        self.draw_finder(size - 4, 3);
        self.draw_finder(3, size - 4);
        if self.version >= 2 {
            let c = size - 7;
            for dy in -2i32..=2 {
                for dx in -2i32..=2 {
                    let d = dx.abs().max(dy.abs());
                    self.set_func((c as i32 + dx) as usize, (c as i32 + dy) as usize, d != 1);
                }
            }
        }
        self.draw_format_bits(ecl, mask);
    }

    fn draw_finder(&mut self, cx: usize, cy: usize) {
        for dy in -4i32..=4 {
            for dx in -4i32..=4 {
                let d = dx.abs().max(dy.abs());
                let (x, y) = (cx as i32 + dx, cy as i32 + dy);
                if x >= 0 && y >= 0 && (x as usize) < self.size && (y as usize) < self.size {
                    self.set_func(x as usize, y as usize, d != 2 && d != 4);
                }
            }
        }
    }

    pub(crate) fn draw_format_bits(&mut self, ecl: EcLevel, mask: u32) {
        let bits = format_code(ecl, mask);
        let size = self.size;
        let bit = |i: usize| (bits >> i) & 1 == 1;
        for i in 0..=5 {
            self.set_func(8, i, bit(i));
        }
        self.set_func(8, 7, bit(6));
        self.set_func(8, 8, bit(7));
        self.set_func(7, 8, bit(8));
        for i in 9..15 {
            self.set_func(14 - i, 8, bit(i));
        }
        for i in 0..8 {
            self.set_func(size - 1 - i, 8, bit(i));
        }
        for i in 8..15 {
            self.set_func(8, size - 15 + i, bit(i));
        }
        self.set_func(8, size - 8, true);
    }

    /// Zig-zag placement positions of data modules, in codeword bit order.
    pub(crate) fn data_positions(&self) -> Vec<(usize, usize)> {
        let size = self.size;
        let mut out = Vec::new();
        let mut right = size as i32 - 1;
        while right >= 1 {
            if right == 6 {
                right = 5;
            }
            for vert in 0..size {
                for j in 0..2 {
                    let x = (right - j) as usize;
                    let upward = ((right + 1) & 2) == 0;
                    let y = if upward { size - 1 - vert } else { vert };
                    if !self.is_func[y * size + x] {
                        out.push((x, y));
                    }
                }
            }
            right -= 2;
        }
        out
    }

    fn draw_codewords(&mut self, data: &[u8]) {
        let pos = self.data_positions();
        for (i, (x, y)) in pos.into_iter().enumerate() {
            let dark = if i < data.len() * 8 { (data[i >> 3] >> (7 - (i & 7))) & 1 == 1 } else { false };
            self.modules[y * self.size + x] = dark;
        }
    }

    fn apply_mask(&mut self, mask: u32) {
        let size = self.size;
        for y in 0..size {
            for x in 0..size {
                if !self.is_func[y * size + x] && mask_hit(mask, x, y) {
                    self.modules[y * size + x] ^= true;
                }
            }
        }
    }

    fn penalty(&self) -> u32 {
        let size = self.size;
        let g = |x: usize, y: usize| self.modules[y * size + x];
        let mut result = 0u32;

        // N1 (runs) and N3 (finder-like pattern), rows then columns.
        for transpose in [false, true] {
            for a in 0..size {
                let line: Vec<bool> = (0..size).map(|b| if transpose { g(a, b) } else { g(b, a) }).collect();
                let mut run = 1;
                for i in 1..size {
                    if line[i] == line[i - 1] {
                        run += 1;
                    } else {
                        if run >= 5 {
                            result += 3 + (run - 5) as u32;
                        }
                        run = 1;
                    }
                }
                if run >= 5 {
                    result += 3 + (run - 5) as u32;
                }
                let pat1 = [true, false, true, true, true, false, true, false, false, false, false];
                let pat2 = [false, false, false, false, true, false, true, true, true, false, true];
                for w in line.windows(11) {
                    if w == pat1 || w == pat2 {
                        result += 40;
                    }
                }
            }
        }
        // N2: 2x2 blocks.
        for y in 0..size - 1 {
            for x in 0..size - 1 {
                let c = g(x, y);
                if c == g(x + 1, y) && c == g(x, y + 1) && c == g(x + 1, y + 1) {
                    result += 3;
                }
            }
        }
        // N4: dark proportion.
        let dark = self.modules.iter().filter(|&&b| b).count() as i64;
        let total = (size * size) as i64;
        let k = ((dark * 20 - total * 10).abs() + total - 1) / total - 1;
        result += (k.max(0) as u32) * 10;
        result
    }
}

fn mask_hit(mask: u32, x: usize, y: usize) -> bool {
    let (x, y) = (x as u32, y as u32);
    match mask {
        0 => (x + y) % 2 == 0,
        1 => y % 2 == 0,
        2 => x % 3 == 0,
        3 => (x + y) % 3 == 0,
        4 => (x / 3 + y / 2) % 2 == 0,
        5 => x * y % 2 + x * y % 3 == 0,
        6 => (x * y % 2 + x * y % 3) % 2 == 0,
        7 => ((x + y) % 2 + x * y % 3) % 2 == 0,
        _ => unreachable!(),
    }
}

/// 15-bit BCH-protected, masked format information.
pub(crate) fn format_code(ecl: EcLevel, mask: u32) -> u32 {
    let data = (ecl.format_bits() << 3) | mask;
    let mut rem = data;
    for _ in 0..10 {
        rem = (rem << 1) ^ ((rem >> 9) * 0x537);
    }
    ((data << 10) | rem) ^ 0x5412
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_finder(q: &QrMatrix, ox: usize, oy: usize) {
        for dy in 0..7 {
            for dx in 0..7 {
                let ring = (dx.min(6 - dx)).min(dy.min(6 - dy));
                let expect = ring != 1; // ring 0 dark, ring 1 light, core (2,3) dark
                assert_eq!(q.get(ox + dx, oy + dy), expect, "finder at ({ox},{oy}) +({dx},{dy})");
            }
        }
    }

    #[test]
    fn rs_known_vector() {
        // HELLO WORLD, version 1-M (from the ISO example).
        let data = [32u8, 91, 11, 120, 209, 114, 220, 77, 67, 64, 236, 17, 236, 17, 236, 17];
        assert_eq!(rs_remainder(&data, 10), vec![196, 35, 39, 119, 235, 215, 231, 226, 93, 23]);
    }

    #[test]
    fn size_and_finders() {
        for (len, ver) in [(0usize, 1usize), (10, 1), (14, 1), (15, 2), (26, 2), (42, 3), (62, 4), (84, 5), (106, 6)] {
            let q = QrMatrix::encode_payload(&"a".repeat(len));
            assert_eq!(q.size, 17 + 4 * ver, "len {len}");
            assert_eq!(q.modules.len(), q.size * q.size);
            let s = q.size;
            check_finder(&q, 0, 0);
            check_finder(&q, s - 7, 0);
            check_finder(&q, 0, s - 7);
            // separators light
            for i in 0..8 {
                assert!(!q.get(7, i) && !q.get(i, 7));
                assert!(!q.get(s - 8, i) && !q.get(s - 1 - i, 7));
                assert!(!q.get(7, s - 1 - i) && !q.get(i, s - 8));
            }
            // timing
            for i in 8..s - 8 {
                assert_eq!(q.get(6, i), i % 2 == 0);
                assert_eq!(q.get(i, 6), i % 2 == 0);
            }
            assert!(q.get(8, s - 8), "dark module");
            if ver >= 2 {
                let c = s - 7;
                assert!(q.get(c, c));
                assert!(!q.get(c + 1, c) && !q.get(c, c - 1));
                assert!(q.get(c + 2, c + 2) && q.get(c - 2, c + 2));
            }
        }
    }

    /// Full decode of our own output: read format, unmask, deinterleave, check RS, parse payload.
    fn decode(q: &QrMatrix) -> String {
        let s = q.size;
        let version = q.version();
        // Read format bits (copy 1).
        let mut bits = 0u32;
        let pos1: Vec<(usize, usize)> = (0..=5)
            .map(|i| (8, i))
            .chain([(8, 7), (8, 8), (7, 8)])
            .chain((9..15).map(|i| (14 - i, 8)))
            .collect();
        for (i, &(x, y)) in pos1.iter().enumerate() {
            bits |= (q.get(x, y) as u32) << i;
        }
        // Copy 2 must agree.
        let mut bits2 = 0u32;
        for i in 0..8 {
            bits2 |= (q.get(s - 1 - i, 8) as u32) << i;
        }
        for i in 8..15 {
            bits2 |= (q.get(8, s - 15 + i) as u32) << i;
        }
        assert_eq!(bits, bits2);
        let mut found = None;
        for ecl in [EcLevel::L, EcLevel::M] {
            for mask in 0..8 {
                if format_code(ecl, mask) == bits {
                    found = Some((ecl, mask));
                }
            }
        }
        let (ecl, mask) = found.expect("valid format info");

        let mut b = Builder::new(version);
        b.draw_function_patterns(ecl, mask);
        let pos = b.data_positions();
        let (data_cw, ec_len, blocks) = ec_params(version, ecl);
        let total = TOTAL_CODEWORDS[version];
        let mut cw = vec![0u8; total];
        for i in 0..total * 8 {
            let (x, y) = pos[i];
            let dark = q.get(x, y) ^ mask_hit(mask, x, y);
            cw[i >> 3] |= (dark as u8) << (7 - (i & 7));
        }
        let per_block = data_cw / blocks;
        let mut data = vec![Vec::new(); blocks];
        let mut ecs = vec![Vec::new(); blocks];
        for i in 0..per_block {
            for bl in 0..blocks {
                data[bl].push(cw[i * blocks + bl]);
            }
        }
        for i in 0..ec_len {
            for bl in 0..blocks {
                ecs[bl].push(cw[per_block * blocks + i * blocks + bl]);
            }
        }
        let mut stream = Vec::new();
        for bl in 0..blocks {
            assert_eq!(rs_remainder(&data[bl], ec_len), ecs[bl], "RS check block {bl}");
            stream.extend_from_slice(&data[bl]);
        }
        assert_eq!(stream[0] >> 4, 0b0100, "byte mode");
        let n = (((stream[0] & 0x0F) as usize) << 4) | (stream[1] >> 4) as usize;
        let out: Vec<u8> = (0..n).map(|i| (stream[1 + i] << 4) | (stream[2 + i] >> 4)).collect();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn encode_decode_roundtrip() {
        let texts = [
            String::new(),
            "HELLO WORLD".to_string(),
            "https://keymesh.example/join#密钥网络".to_string(),
            "keymesh://pair?id=7f3a9c&key=".to_string() + &"Zx9".repeat(25),
            "x".repeat(100),
            "y".repeat(134),
        ];
        for t in texts {
            let q = QrMatrix::encode_payload(&t);
            assert_eq!(decode(&q), t);
        }
    }

    #[test]
    fn oversize_is_truncated_not_panic() {
        let q = QrMatrix::encode_payload(&"é".repeat(200));
        assert_eq!(q.size, 41);
    }
}
