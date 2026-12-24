//! Defines the [`Root`] component and its sub-components for a headless, zero-dependency
//! ISO/IEC 18004 QR code primitive with Reed-Solomon error correction (`L`, `M`, `Q`, `H`),
//! module shapes (`Square`, `Rounded`, `Dots`), quiet-zone control, and center logo overlay slot.

use dioxus_core::prelude::*;

/// Reed-Solomon error correction level for QR code generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QrErrorCorrection {
    /// ~7% error recovery capacity.
    Low,
    /// ~15% error recovery capacity (default).
    #[default]
    Medium,
    /// ~25% error recovery capacity.
    Quartile,
    /// ~30% error recovery capacity (recommended when using a center logo overlay).
    High,
}

impl QrErrorCorrection {
    /// Returns the `data-level` string attribute value.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Low => "L",
            Self::Medium => "M",
            Self::Quartile => "Q",
            Self::High => "H",
        }
    }

    fn format_bits(self) -> u16 {
        match self {
            Self::Low => 0b01,
            Self::Medium => 0b00,
            Self::Quartile => 0b11,
            Self::High => 0b10,
        }
    }
}

/// Visual geometry for individual QR code modules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QrShape {
    /// Classic sharp square modules.
    #[default]
    Square,
    /// Slightly rounded square modules.
    Rounded,
    /// Circular dot modules.
    Dots,
}

impl QrShape {
    /// Returns the `data-shape` string attribute value.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Square => "square",
            Self::Rounded => "rounded",
            Self::Dots => "dots",
        }
    }
}

/// Lifecycle state for dynamic QR codes (payments, 2FA pairing, remote device linking).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QrStatus {
    /// QR code is active and scannable (default).
    #[default]
    Active,
    /// QR code is being generated or refreshed.
    Loading,
    /// QR code token has expired; prompts the user to refresh.
    Expired,
    /// QR code was successfully scanned/verified.
    Scanned,
    /// QR code is protected behind a passcode/PIN gate until unlocked.
    Locked,
}

impl QrStatus {
    /// Returns the `data-status` string attribute value.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Loading => "loading",
            Self::Expired => "expired",
            Self::Scanned => "scanned",
            Self::Locked => "locked",
        }
    }
}

/// Visual presentation style for [`Timer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QrTimerStyle {
    /// Inline text readout (`"Expires in 00:58"`).
    #[default]
    Inline,
    /// Circular floating corner badge (`58` / `sec`) common in mobile payment apps.
    FloatingBadge,
    /// Compact circular SVG countdown ring.
    Ring,
}

impl QrTimerStyle {
    /// Returns the `data-timer-style` string attribute value.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Inline => "inline",
            Self::FloatingBadge => "floating-badge",
            Self::Ring => "ring",
        }
    }
}

/// Helper builders for common structured QR code payloads.
pub struct QrPayload;

impl QrPayload {
    fn escape_wifi(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        for ch in s.chars() {
            if matches!(ch, '\\' | ';' | ',' | ':' | '"') {
                out.push('\\');
            }
            out.push(ch);
        }
        out
    }

    fn percent_encode(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        for b in s.bytes() {
            if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
                out.push(b as char);
            } else {
                out.push_str(&format!("%{b:02X}"));
            }
        }
        out
    }

    /// Builds a standard Wi-Fi network QR payload (`WIFI:T:WPA;S:...;P:...;;`).
    pub fn wifi(ssid: &str, password: &str, security: &str) -> String {
        let sec = Self::escape_wifi(security);
        let s = Self::escape_wifi(ssid);
        let p = Self::escape_wifi(password);
        format!("WIFI:T:{sec};S:{s};P:{p};;")
    }

    /// Builds a compact vCard 3.0 contact QR payload.
    pub fn vcard(name: &str, phone: &str, email: &str) -> String {
        format!("BEGIN:VCARD\nVERSION:3.0\nFN:{name}\nTEL:{phone}\nEMAIL:{email}\nEND:VCARD")
    }

    /// Builds a `mailto:` QR payload.
    pub fn mailto(email: &str, subject: &str) -> String {
        format!("mailto:{email}?subject={}", Self::percent_encode(subject))
    }

    /// Builds a standard 2FA TOTP authenticator URI (`otpauth://totp/...`).
    pub fn totp(issuer: &str, account: &str, secret: &str) -> String {
        format!(
            "otpauth://totp/{}:{}?secret={}&issuer={}",
            Self::percent_encode(issuer),
            Self::percent_encode(account),
            Self::percent_encode(secret),
            Self::percent_encode(issuer)
        )
    }

    /// Builds a structured payment QR/barcode payload (e.g. Pay/Receive wallet token).
    pub fn payment(
        scheme: &str,
        target: &str,
        amount: Option<&str>,
        reference: Option<&str>,
    ) -> String {
        let mut out = format!("{scheme}://{target}");
        let mut sep = '?';
        if let Some(amt) = amount {
            out.push_str(&format!("{sep}amount={amt}"));
            sep = '&';
        }
        if let Some(r) = reference {
            out.push_str(&format!("{sep}ref={r}"));
        }
        out
    }
}

// Standard ISO/IEC 15417 Code 128 symbol bar-width patterns (indices 0..=106).
const CODE128_PATTERNS: [&str; 107] = [
    "212222", "222122", "222221", "121223", "121322", "131222", "122213", "122312", "132212",
    "221213", "221312", "231212", "112232", "122132", "122231", "113222", "123122", "123221",
    "223211", "221132", "221231", "213212", "223112", "312131", "311222", "321122", "321221",
    "312212", "322112", "322211", "212123", "212321", "232121", "111323", "131123", "131321",
    "112313", "132113", "132311", "211313", "231113", "231311", "112133", "112331", "132131",
    "113123", "113321", "133121", "313121", "211331", "231131", "213113", "213311", "213131",
    "311123", "311321", "331121", "312113", "312311", "332111", "314111", "221411", "431111",
    "111224", "111422", "121124", "121421", "141122", "141221", "112214", "112412", "122114",
    "122411", "142112", "142211", "241211", "221114", "413111", "241112", "134111", "111242",
    "121142", "121241", "114212", "124112", "124211", "411212", "421112", "421211", "212141",
    "214121", "412121", "111143", "111341", "131141", "114113", "114311", "411113", "411311",
    "113141", "114131", "311141", "411131", "211412", "211214", "211232", "2331112",
];

/// Encodes an ASCII string into Code 128-B module runs `(x, width)` plus total module width.
pub fn encode_code128_bars(input: &str) -> (usize, Vec<(usize, usize)>) {
    let mut codes: Vec<usize> = vec![104]; // Start Code B
    let mut checksum: usize = 104;
    for (idx, b) in input.bytes().enumerate() {
        let val = if (32..=126).contains(&b) {
            (b - 32) as usize
        } else {
            0
        };
        codes.push(val);
        checksum += val * (idx + 1);
    }
    codes.push(checksum % 103);
    codes.push(106); // Stop

    let mut x = 10usize; // 10-module left quiet zone
    let mut bars = Vec::new();
    for code in codes {
        let pat = CODE128_PATTERNS[code];
        for (i, ch) in pat.bytes().enumerate() {
            let w = (ch - b'0') as usize;
            if i % 2 == 0 {
                bars.push((x, w));
            }
            x += w;
        }
    }
    (x + 10, bars) // + 10-module right quiet zone
}

/// Encoded boolean QR code matrix (dark = `true`, light = `false`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrMatrix {
    /// Width and height of the QR code in modules (excluding quiet zone).
    pub size: usize,
    /// Row-major module grid of length `size * size`.
    pub modules: Vec<bool>,
}

impl QrMatrix {
    /// Returns whether the module at `(x, y)` is dark.
    pub fn get(&self, x: usize, y: usize) -> bool {
        if x >= self.size || y >= self.size {
            return false;
        }
        y.checked_mul(self.size)
            .and_then(|row| row.checked_add(x))
            .and_then(|idx| self.modules.get(idx))
            .copied()
            .unwrap_or(false)
    }

    /// Serializes this QR matrix to a standalone `<svg>` document string for export or download.
    pub fn to_svg(
        &self,
        size_px: u32,
        quiet_zone: u32,
        shape: QrShape,
        fg_color: &str,
        bg_color: &str,
    ) -> String {
        let qz = (quiet_zone as usize).min(16);
        let total = self.size + qz * 2;
        let rx = match shape {
            QrShape::Square => "0",
            QrShape::Rounded => "0.3",
            QrShape::Dots => "0.5",
        };
        let rendering = if shape == QrShape::Square {
            "crispEdges"
        } else {
            "geometricPrecision"
        };
        let mut svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" role="img" aria-label="QR code" width="{size_px}" height="{size_px}" viewBox="0 0 {total} {total}" shape-rendering="{rendering}"><rect x="0" y="0" width="{total}" height="{total}" fill="{bg_color}"/>"#
        );
        for y in 0..self.size {
            for x in 0..self.size {
                if self.get(x, y) {
                    svg.push_str(&format!(
                        r#"<rect x="{}" y="{}" width="1" height="1" rx="{rx}" fill="{fg_color}"/>"#,
                        x + qz,
                        y + qz
                    ));
                }
            }
        }
        svg.push_str("</svg>");
        svg
    }
}

/// Encodes `value` and returns a standalone `<svg>` QR code string ready for download or export.
pub fn render_qr_svg(
    value: &str,
    level: QrErrorCorrection,
    size_px: u32,
    quiet_zone: u32,
    shape: QrShape,
    fg_color: &str,
    bg_color: &str,
) -> String {
    let matrix = encode_qr_matrix(value.as_bytes(), level);
    matrix.to_svg(size_px, quiet_zone, shape, fg_color, bg_color)
}

/// Encodes an ASCII string into a standalone ISO/IEC 15417 Code 128-B `<svg>` barcode string.
pub fn render_code128_svg(input: &str, height: u32, fg_color: &str, bg_color: &str) -> String {
    let (total_w, bars) = encode_code128_bars(input);
    let h = height.max(1);
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" role="img" aria-label="Code128 Barcode" width="100%" height="{h}" viewBox="0 0 {total_w} {h}" preserveAspectRatio="none" shape-rendering="crispEdges"><rect x="0" y="0" width="{total_w}" height="{h}" fill="{bg_color}"/>"#
    );
    for (bx, bw) in bars {
        svg.push_str(&format!(
            r#"<rect x="{bx}" y="0" width="{bw}" height="{h}" fill="{fg_color}"/>"#
        ));
    }
    svg.push_str("</svg>");
    svg
}

// Single-block Byte-mode capacity table for Versions 1..=6 (total_codewords, ec_codewords_per_block, blocks).
// Covers up to 134 bytes (Low) / 58 bytes (High) with real ISO/IEC 18004 Reed-Solomon EC.
struct VersionSpec {
    version: usize,
    total_cw: usize,
    ec_per_block: usize,
    blocks: usize,
    align: &'static [usize],
}

fn version_spec(version: usize, level: QrErrorCorrection) -> VersionSpec {
    let (total_cw, align): (usize, &'static [usize]) = match version {
        1 => (26, &[]),
        2 => (44, &[6, 18]),
        3 => (70, &[6, 22]),
        4 => (100, &[6, 26]),
        5 => (134, &[6, 30]),
        _ => (172, &[6, 34]),
    };
    let (ec_per_block, blocks) = match (version, level) {
        (1, QrErrorCorrection::Low) => (7, 1),
        (1, QrErrorCorrection::Medium) => (10, 1),
        (1, QrErrorCorrection::Quartile) => (13, 1),
        (1, QrErrorCorrection::High) => (17, 1),

        (2, QrErrorCorrection::Low) => (10, 1),
        (2, QrErrorCorrection::Medium) => (16, 1),
        (2, QrErrorCorrection::Quartile) => (22, 1),
        (2, QrErrorCorrection::High) => (28, 1),

        (3, QrErrorCorrection::Low) => (15, 1),
        (3, QrErrorCorrection::Medium) => (26, 1),
        (3, QrErrorCorrection::Quartile) => (18, 2),
        (3, QrErrorCorrection::High) => (22, 2),

        (4, QrErrorCorrection::Low) => (20, 1),
        (4, QrErrorCorrection::Medium) => (18, 2),
        (4, QrErrorCorrection::Quartile) => (26, 2),
        (4, QrErrorCorrection::High) => (16, 4),

        (5, QrErrorCorrection::Low) => (26, 1),
        (5, QrErrorCorrection::Medium) => (24, 2),
        (5, QrErrorCorrection::Quartile) => (18, 4),
        (5, QrErrorCorrection::High) => (22, 4),

        (_, QrErrorCorrection::Low) => (18, 2),
        (_, QrErrorCorrection::Medium) => (16, 4),
        (_, QrErrorCorrection::Quartile) => (24, 4),
        (_, QrErrorCorrection::High) => (28, 4),
    };
    VersionSpec {
        version,
        total_cw,
        ec_per_block,
        blocks,
        align,
    }
}

fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut res = 0u8;
    for _ in 0..8 {
        if (b & 1) != 0 {
            res ^= a;
        }
        let hi = (a & 0x80) != 0;
        a <<= 1;
        if hi {
            a ^= 0x1d;
        }
        b >>= 1;
    }
    res
}

fn rs_generator(degree: usize) -> Vec<u8> {
    let mut poly = vec![1u8];
    let mut root = 1u8;
    for _ in 0..degree {
        let mut next = vec![0u8; poly.len() + 1];
        for (i, &c) in poly.iter().enumerate() {
            next[i] ^= c;
            next[i + 1] ^= gf_mul(c, root);
        }
        poly = next;
        root = gf_mul(root, 2);
    }
    poly
}

fn rs_remainder(data: &[u8], ec_len: usize) -> Vec<u8> {
    let gen = rs_generator(ec_len);
    let mut rem = vec![0u8; ec_len];
    for &byte in data {
        let factor = byte ^ rem[0];
        rem.rotate_left(1);
        rem[ec_len - 1] = 0;
        for i in 0..ec_len {
            rem[i] ^= gf_mul(gen[i + 1], factor);
        }
    }
    rem
}

/// Encodes `data` into a scannable ISO/IEC 18004 QR code matrix (Versions 1..=6, byte mode).
///
/// If the payload exceeds Version 6 capacity for the chosen error-correction level, it
/// gracefully truncates to the maximum supported byte length so UI rendering never panics.
pub fn encode_qr_matrix(data: &[u8], level: QrErrorCorrection) -> QrMatrix {
    let spec = (1..=6)
        .map(|v| version_spec(v, level))
        .find(|s| {
            let data_cw = s.total_cw - s.ec_per_block * s.blocks;
            data.len() + 2 <= data_cw
        })
        .unwrap_or_else(|| version_spec(6, level));

    let data_cw = spec.total_cw - spec.ec_per_block * spec.blocks;
    let payload = &data[..data.len().min(data_cw.saturating_sub(2))];

    // Bit buffer: 4-bit Byte mode (0100) + 8-bit length + payload bytes + 4-bit terminator
    let mut bits: Vec<bool> = Vec::with_capacity(data_cw * 8);
    let push_bits = |buf: &mut Vec<bool>, val: u32, count: usize| {
        for i in (0..count).rev() {
            buf.push(((val >> i) & 1) != 0);
        }
    };
    push_bits(&mut bits, 0b0100, 4);
    push_bits(&mut bits, payload.len() as u32, 8);
    for &b in payload {
        push_bits(&mut bits, b as u32, 8);
    }
    let terminator = (data_cw * 8).saturating_sub(bits.len()).min(4);
    push_bits(&mut bits, 0, terminator);
    while !bits.len().is_multiple_of(8) {
        bits.push(false);
    }

    let mut codewords: Vec<u8> = bits
        .chunks(8)
        .map(|chunk| {
            chunk
                .iter()
                .fold(0u8, |acc, &bit| (acc << 1) | u8::from(bit))
        })
        .collect();

    let mut pad_idx = 0usize;
    while codewords.len() < data_cw {
        codewords.push(if pad_idx.is_multiple_of(2) {
            0xEC
        } else {
            0x11
        });
        pad_idx += 1;
    }

    // Split into RS blocks and interleave data + EC codewords
    let short_blocks = spec.blocks - (data_cw % spec.blocks);
    let short_len = data_cw / spec.blocks;
    let mut data_blocks: Vec<&[u8]> = Vec::with_capacity(spec.blocks);
    let mut ec_blocks: Vec<Vec<u8>> = Vec::with_capacity(spec.blocks);
    let mut offset = 0;
    for b in 0..spec.blocks {
        let len = if b < short_blocks {
            short_len
        } else {
            short_len + 1
        };
        let slice = &codewords[offset..offset + len];
        offset += len;
        ec_blocks.push(rs_remainder(slice, spec.ec_per_block));
        data_blocks.push(slice);
    }

    let mut interleaved = Vec::with_capacity(spec.total_cw);
    let max_data_len = short_len + usize::from(short_blocks < spec.blocks);
    for i in 0..max_data_len {
        for blk in &data_blocks {
            if i < blk.len() {
                interleaved.push(blk[i]);
            }
        }
    }
    for i in 0..spec.ec_per_block {
        for ec in &ec_blocks {
            interleaved.push(ec[i]);
        }
    }

    let size = spec.version * 4 + 17;
    let mut modules = vec![false; size * size];
    let mut reserved = vec![false; size * size];

    let set_fn = |mods: &mut [bool], res: &mut [bool], x: usize, y: usize, dark: bool| {
        mods[y * size + x] = dark;
        res[y * size + x] = true;
    };

    // Finder patterns + separators
    for (fx, fy) in [
        (0isize, 0isize),
        (size as isize - 7, 0),
        (0, size as isize - 7),
    ] {
        for dy in -1..=7 {
            for dx in -1..=7 {
                let x = fx + dx;
                let y = fy + dy;
                if x >= 0 && y >= 0 && (x as usize) < size && (y as usize) < size {
                    let in_outer = (0..=6).contains(&dx) && (0..=6).contains(&dy);
                    let on_border = dx == 0 || dx == 6 || dy == 0 || dy == 6;
                    let in_center = (2..=4).contains(&dx) && (2..=4).contains(&dy);
                    set_fn(
                        &mut modules,
                        &mut reserved,
                        x as usize,
                        y as usize,
                        in_outer && (on_border || in_center),
                    );
                }
            }
        }
    }

    // Timing patterns
    for i in 8..(size - 8) {
        let dark = i.is_multiple_of(2);
        set_fn(&mut modules, &mut reserved, i, 6, dark);
        set_fn(&mut modules, &mut reserved, 6, i, dark);
    }

    // Alignment patterns
    for &ay in spec.align {
        for &ax in spec.align {
            if reserved[ay * size + ax] {
                continue;
            }
            for dy in -2isize..=2 {
                for dx in -2isize..=2 {
                    let dark = dx.abs().max(dy.abs()) != 1;
                    set_fn(
                        &mut modules,
                        &mut reserved,
                        (ax as isize + dx) as usize,
                        (ay as isize + dy) as usize,
                        dark,
                    );
                }
            }
        }
    }

    // Reserve format info areas + dark module
    for i in 0..9 {
        if i != 6 {
            reserved[8 * size + i] = true;
            reserved[i * size + 8] = true;
        }
    }
    for i in 0..8 {
        reserved[8 * size + (size - 1 - i)] = true;
        reserved[(size - 1 - i) * size + 8] = true;
    }
    set_fn(&mut modules, &mut reserved, 8, size - 8, true);

    // Place data bits in zig-zag columns and apply Mask 0 ((x + y) % 2 == 0)
    let mut bit_idx = 0usize;
    let total_bits = interleaved.len() * 8;
    let mut right = (size - 1) as isize;
    let mut upward = true;
    while right >= 1 {
        if right == 6 {
            right -= 1;
        }
        for step in 0..size {
            let y = if upward { size - 1 - step } else { step };
            for dx in 0..2 {
                let x = (right - dx) as usize;
                if !reserved[y * size + x] {
                    let raw = if bit_idx < total_bits {
                        let byte = interleaved[bit_idx / 8];
                        ((byte >> (7 - (bit_idx % 8))) & 1) != 0
                    } else {
                        false
                    };
                    bit_idx += 1;
                    let mask = (x + y).is_multiple_of(2);
                    modules[y * size + x] = raw ^ mask;
                }
            }
        }
        upward = !upward;
        right -= 2;
    }

    // Write 15-bit BCH format info for (level, mask 0)
    let data_fmt = level.format_bits() << 3;
    let mut rem = data_fmt << 10;
    for i in (0..5).rev() {
        if (rem & (1 << (i + 10))) != 0 {
            rem ^= 0b101_0011_0111 << i;
        }
    }
    let fmt = ((data_fmt << 10) | rem) ^ 0b101_0100_0001_0010;
    let fmt_bit = |i: usize| ((fmt >> i) & 1) != 0;

    let coords_a = [
        (8, 0),
        (8, 1),
        (8, 2),
        (8, 3),
        (8, 4),
        (8, 5),
        (8, 7),
        (8, 8),
        (7, 8),
        (5, 8),
        (4, 8),
        (3, 8),
        (2, 8),
        (1, 8),
        (0, 8),
    ];
    for (i, &(x, y)) in coords_a.iter().enumerate() {
        modules[y * size + x] = fmt_bit(i);
    }
    for i in 0..8 {
        modules[8 * size + (size - 1 - i)] = fmt_bit(i);
    }
    for i in 8..15 {
        modules[(size - 15 + i) * size + 8] = fmt_bit(i);
    }

    QrMatrix { size, modules }
}

#[derive(Clone)]
struct QrCtx {
    value: ReadSignal<String>,
    matrix: Memo<QrMatrix>,
    size_px: ReadSignal<u32>,
    quiet_zone: ReadSignal<u32>,
    shape: ReadSignal<QrShape>,
    status: ReadSignal<QrStatus>,
    remaining_secs: ReadSignal<Option<u32>>,
    total_secs: Signal<u32>,
    on_refresh: Callback<()>,
    on_unlock: Callback<String>,
    fg_color: ReadSignal<String>,
    bg_color: ReadSignal<String>,
    aria_label: String,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Text, URL, Wi-Fi config, or payment payload to encode.
    pub value: ReadSignal<String>,
    /// Error correction level. Defaults to [`QrErrorCorrection::Medium`].
    #[props(default)]
    pub level: ReadSignal<QrErrorCorrection>,
    /// Rendered SVG width and height in pixels. Defaults to `192`.
    #[props(default = ReadSignal::new(Signal::new(192)))]
    pub size: ReadSignal<u32>,
    /// Quiet-zone margin around the matrix in modules. Defaults to `4`.
    #[props(default = ReadSignal::new(Signal::new(4)))]
    pub quiet_zone: ReadSignal<u32>,
    /// Module visual geometry (`Square`, `Rounded`, `Dots`).
    #[props(default)]
    pub shape: ReadSignal<QrShape>,
    /// Lifecycle status (`Active`, `Loading`, `Expired`, `Scanned`).
    #[props(default)]
    pub status: ReadSignal<QrStatus>,
    /// Optional remaining validity duration in seconds for expiring QR codes.
    #[props(default)]
    pub expires_in_secs: ReadSignal<Option<u32>>,
    /// Callback fired when the user clicks the refresh control on an expired QR code.
    #[props(default)]
    pub on_refresh: Callback<()>,
    /// Callback fired when `expires_in_secs` reaches `Some(0)`.
    #[props(default)]
    pub on_expire: Callback<()>,
    /// Callback fired when the user submits a passcode to unlock a [`QrStatus::Locked`] QR code.
    #[props(default)]
    pub on_unlock: Callback<String>,
    /// Initial total validity window in seconds (used for ring countdown progress). Defaults to `60`.
    #[props(default = 60)]
    pub total_secs: u32,
    /// Foreground module fill color. Defaults to `"currentColor"`.
    #[props(default = ReadSignal::new(Signal::new("currentColor".to_string())))]
    pub fg_color: ReadSignal<String>,
    /// Background fill color. Defaults to `"transparent"`.
    #[props(default = ReadSignal::new(Signal::new("transparent".to_string())))]
    pub bg_color: ReadSignal<String>,
    /// Accessible label for screen readers. Defaults to `"QR code"`.
    #[props(default = "QR code".to_string())]
    pub aria_label: String,
    /// Additional attributes on the root container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional children (defaults to rendering [`Frame`]).
    #[props(default)]
    pub children: Option<Element>,
}

/// Root provider and container for a headless QR code component.
#[component]
pub fn Root(props: RootProps) -> Element {
    let value = props.value;
    let level = props.level;
    let matrix = use_memo(move || encode_qr_matrix(value().as_bytes(), level()));

    let expires_in = props.expires_in_secs;
    let on_expire = props.on_expire;
    use_effect(move || {
        if expires_in() == Some(0) {
            on_expire.call(());
        }
    });

    let effective_status =
        if (props.status)() == QrStatus::Active && (props.expires_in_secs)() == Some(0) {
            QrStatus::Expired
        } else {
            (props.status)()
        };

    let mut total_secs_sig = use_signal(|| props.total_secs.max(1));
    let target_total = props.total_secs.max(1);
    if *total_secs_sig.peek() != target_total {
        total_secs_sig.set(target_total);
    }

    use_context_provider(|| QrCtx {
        value: props.value,
        matrix,
        size_px: props.size,
        quiet_zone: props.quiet_zone,
        shape: props.shape,
        status: props.status,
        remaining_secs: props.expires_in_secs,
        total_secs: total_secs_sig,
        on_refresh: props.on_refresh,
        on_unlock: props.on_unlock,
        fg_color: props.fg_color,
        bg_color: props.bg_color,
        aria_label: props.aria_label.clone(),
    });

    let children = props.children.unwrap_or_else(|| rsx! { Frame {} });

    rsx! {
        div {
            "data-qr-root": "true",
            "data-level": (props.level)().as_str(),
            "data-shape": (props.shape)().as_str(),
            "data-status": effective_status.as_str(),
            ..props.attributes,
            {children}
        }
    }
}

/// Props for [`Frame`].
#[derive(Props, Clone, PartialEq)]
pub struct FrameProps {
    /// Additional attributes on the `<svg>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Renders the scannable `<svg>` matrix inside [`Root`].
#[component]
pub fn Frame(props: FrameProps) -> Element {
    let ctx = use_context::<QrCtx>();
    let matrix = (ctx.matrix)();
    let qz = ((ctx.quiet_zone)() as usize).min(16);
    let total = matrix.size + qz * 2;
    let px = (ctx.size_px)();
    let shape = (ctx.shape)();
    let fg = (ctx.fg_color)();
    let bg = (ctx.bg_color)();
    let label = ctx.aria_label.clone();

    let rx = match shape {
        QrShape::Square => "0",
        QrShape::Rounded => "0.3",
        QrShape::Dots => "0.5",
    };

    rsx! {
        svg {
            role: "img",
            "aria-label": "{label}",
            width: "{px}",
            height: "{px}",
            view_box: "0 0 {total} {total}",
            shape_rendering: if shape == QrShape::Square { "crispEdges" } else { "geometricPrecision" },
            ..props.attributes,
            rect {
                x: "0",
                y: "0",
                width: "{total}",
                height: "{total}",
                fill: "{bg}",
            }
            for y in 0..matrix.size {
                for x in 0..matrix.size {
                    if matrix.get(x, y) {
                        rect {
                            key: "m-{x}-{y}",
                            x: "{x + qz}",
                            y: "{y + qz}",
                            width: "1",
                            height: "1",
                            rx: "{rx}",
                            fill: "{fg}",
                        }
                    }
                }
            }
        }
    }
}

/// Props for [`Overlay`].
#[derive(Props, Clone, PartialEq)]
pub struct OverlayProps {
    /// Additional attributes on the center overlay slot.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Logo, icon, or badge centered on top of the QR code.
    pub children: Element,
}

/// Centered logo/badge overlay slot (recommended with [`QrErrorCorrection::High`]).
#[component]
pub fn Overlay(props: OverlayProps) -> Element {
    rsx! {
        div {
            "data-qr-overlay": "true",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Caption`].
#[derive(Props, Clone, PartialEq)]
pub struct CaptionProps {
    /// Additional attributes on the caption element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Caption content (e.g. URL, Wi-Fi SSID, payment reference).
    pub children: Element,
}

/// Optional caption rendered below the QR code frame.
#[component]
pub fn Caption(props: CaptionProps) -> Element {
    rsx! {
        div {
            "data-qr-caption": "true",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`StatusOverlay`].
#[derive(Props, Clone, PartialEq)]
pub struct StatusOverlayProps {
    /// Label for the refresh button shown when expired. Defaults to `"Refresh QR"`.
    #[props(default = "Refresh QR".to_string())]
    pub refresh_label: String,
    /// Placeholder text for the passcode input when locked. Defaults to `"Enter passcode"`.
    #[props(default = "Enter passcode".to_string())]
    pub passcode_placeholder: String,
    /// Label for the unlock button when locked. Defaults to `"Unlock"`.
    #[props(default = "Unlock".to_string())]
    pub unlock_label: String,
    /// Additional attributes on the status overlay container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional custom overlay children.
    #[props(default)]
    pub children: Option<Element>,
}

/// Interactive status overlay rendered automatically when status is `Expired`, `Loading`, or `Scanned`.
#[component]
pub fn StatusOverlay(props: StatusOverlayProps) -> Element {
    let ctx = use_context::<QrCtx>();
    let status = if (ctx.status)() == QrStatus::Active && (ctx.remaining_secs)() == Some(0) {
        QrStatus::Expired
    } else {
        (ctx.status)()
    };
    if status == QrStatus::Active {
        return rsx! {};
    }

    let mut pin = use_signal(String::new);
    let body = props.children.unwrap_or_else(|| match status {
        QrStatus::Expired => rsx! {
            span { "QR Expired" }
            button {
                r#type: "button",
                "data-qr-refresh": "true",
                onclick: move |_| ctx.on_refresh.call(()),
                "{props.refresh_label}"
            }
        },
        QrStatus::Loading => rsx! {
            span { role: "status", "Generating QR..." }
        },
        QrStatus::Scanned => rsx! {
            span { role: "status", "Scanned ✓" }
        },
        QrStatus::Locked => rsx! {
            span { "Passcode Required" }
            div {
                "data-qr-lock-form": "true",
                input {
                    r#type: "password",
                    inputmode: "numeric",
                    placeholder: "{props.passcode_placeholder}",
                    aria_label: "{props.passcode_placeholder}",
                    value: "{pin}",
                    oninput: move |e: FormEvent| pin.set(e.value()),
                    onkeydown: move |e: KeyboardEvent| {
                        if e.key() == Key::Named(NamedKey::Enter) {
                            ctx.on_unlock.call(pin());
                        }
                    },
                    "data-qr-passcode-input": "true",
                }
                button {
                    r#type: "button",
                    "data-qr-unlock": "true",
                    onclick: move |_| ctx.on_unlock.call(pin()),
                    "{props.unlock_label}"
                }
            }
        },
        QrStatus::Active => rsx! {},
    });

    rsx! {
        div {
            "data-qr-status-overlay": status.as_str(),
            ..props.attributes,
            {body}
        }
    }
}

/// Props for [`Timer`].
#[derive(Props, Clone, PartialEq)]
pub struct TimerProps {
    /// Presentation style (`Inline`, `FloatingBadge`, or `Ring`). Defaults to [`QrTimerStyle::Inline`].
    #[props(default)]
    pub style: QrTimerStyle,
    /// Prefix label before the formatted `MM:SS` countdown (used in `Inline` mode). Defaults to `"Expires in"`.
    #[props(default = "Expires in".to_string())]
    pub prefix: String,
    /// Unit label shown next to or below the remaining seconds (`FloatingBadge` and `Ring`). Defaults to `"sec"`.
    #[props(default = "sec".to_string())]
    pub unit: String,
    /// Text shown when the countdown reaches `0`. Defaults to `"Expired"`.
    #[props(default = "Expired".to_string())]
    pub expired_label: String,
    /// Optional helper label rendered alongside `Ring` (e.g. `"Auto-rotates"`). Defaults to `None`.
    #[props(default)]
    pub label: Option<String>,
    /// Optional custom corner radius (sets `--dx-qr-timer-radius`, e.g. `"9999px"`, `"12px"`, `"0px"`).
    #[props(default)]
    pub radius: Option<String>,
    /// Optional custom children to completely replace the default timer layout.
    #[props(default)]
    pub children: Option<Element>,
    /// Additional attributes on the timer readout element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Accessible, headless-flexible countdown displaying remaining QR validity (`Inline`, `FloatingBadge`, `Ring`, or custom `children`).
#[component]
pub fn Timer(props: TimerProps) -> Element {
    let ctx = use_context::<QrCtx>();
    let Some(secs) = (ctx.remaining_secs)() else {
        return rsx! {};
    };
    let expired = secs == 0;
    let low = secs > 0 && secs <= 10;
    let total = (ctx.total_secs)().max(1);
    let circ = 113.1_f64;
    let frac = (secs as f64 / total as f64).clamp(0.0, 1.0);
    let dashoffset = circ * (1.0 - frac);
    let inline_style = props
        .radius
        .as_deref()
        .map(|r| format!("--dx-qr-timer-radius: {r};"));

    let body = props.children.unwrap_or_else(|| match props.style {
        QrTimerStyle::FloatingBadge => rsx! {
            span { "data-qr-timer-num": "true", "{secs}" }
            if !props.unit.is_empty() {
                span { "data-qr-timer-unit": "true", "{props.unit}" }
            }
        },
        QrTimerStyle::Ring => rsx! {
            div {
                "data-qr-timer-ring": "true",
                svg {
                    width: "44",
                    height: "44",
                    view_box: "0 0 44 44",
                    "aria-hidden": "true",
                    circle {
                        cx: "22", cy: "22", r: "18",
                        fill: "none", stroke: "currentColor", stroke_opacity: "0.2", stroke_width: "3.5",
                    }
                    circle {
                        cx: "22", cy: "22", r: "18",
                        fill: "none", stroke: "currentColor", stroke_width: "3.5", stroke_linecap: "round",
                        stroke_dasharray: "{circ:.1}", stroke_dashoffset: "{dashoffset:.1}",
                        transform: "rotate(-90 22 22)",
                    }
                }
                {
                    let ring_unit = if props.unit == "sec" { "s" } else { props.unit.as_str() };
                    rsx! { span { "data-qr-timer-num": "true", "{secs}{ring_unit}" } }
                }
            }
            if let Some(lbl) = props.label.clone() {
                span { "data-qr-timer-label": "true", "{lbl}" }
            }
        },
        QrTimerStyle::Inline => {
            let text = if expired {
                props.expired_label.clone()
            } else if props.prefix.is_empty() {
                format!("{:02}:{:02}", secs / 60, secs % 60)
            } else {
                format!("{} {:02}:{:02}", props.prefix, secs / 60, secs % 60)
            };
            rsx! { "{text}" }
        }
    });

    rsx! {
        div {
            role: "timer",
            aria_live: "polite",
            "data-qr-timer": "true",
            "data-timer-style": props.style.as_str(),
            "data-expired": expired.then_some("true"),
            "data-low": low.then_some("true"),
            style: inline_style,
            ..props.attributes,
            {body}
        }
    }
}

/// Props for [`Barcode`].
#[derive(Props, Clone, PartialEq)]
pub struct BarcodeProps {
    /// Optional override payload for the 1D Code 128-B barcode (defaults to the [`Root`] QR value).
    #[props(default)]
    pub value: Option<ReadSignal<String>>,
    /// Rendered barcode height in pixels. Defaults to `56`.
    #[props(default = 56)]
    pub height: u32,
    /// Whether to display the human-readable code value below the bars. Defaults to `false`.
    #[props(default = false)]
    pub show_value: bool,
    /// Accessible label for screen readers. Defaults to `"Barcode"`.
    #[props(default = "Barcode".to_string())]
    pub aria_label: String,
    /// Additional attributes on the barcode wrapper.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Pure-Rust ISO/IEC 15417 Code 128-B 1D SVG barcode companion slot for POS/payment & receive cards.
#[component]
pub fn Barcode(props: BarcodeProps) -> Element {
    let ctx = try_use_context::<QrCtx>();
    let raw = props
        .value
        .map(|s| s())
        .or_else(|| ctx.as_ref().map(|c| (c.value)()))
        .unwrap_or_default();
    let (total_w, bars) = encode_code128_bars(&raw);
    let fg = ctx
        .as_ref()
        .map(|c| (c.fg_color)())
        .unwrap_or_else(|| "currentColor".to_string());
    let bg = ctx
        .as_ref()
        .map(|c| (c.bg_color)())
        .unwrap_or_else(|| "transparent".to_string());
    let h = props.height.max(1);

    rsx! {
        div {
            "data-qr-barcode": "true",
            ..props.attributes,
            svg {
                role: "img",
                "aria-label": "{props.aria_label}",
                width: "100%",
                height: "{h}",
                view_box: "0 0 {total_w} {h}",
                preserve_aspect_ratio: "none",
                shape_rendering: "crispEdges",
                rect { x: "0", y: "0", width: "{total_w}", height: "{h}", fill: "{bg}" }
                for (i, (bx, bw)) in bars.into_iter().enumerate() {
                    rect {
                        key: "b-{i}",
                        x: "{bx}",
                        y: "0",
                        width: "{bw}",
                        height: "{h}",
                        fill: "{fg}",
                    }
                }
            }
            if props.show_value {
                div { "data-qr-barcode-value": "true", "{raw}" }
            }
        }
    }
}

/// Props for [`SecretKey`].
#[derive(Props, Clone, PartialEq)]
pub struct SecretKeyProps {
    /// Manual-entry 2FA secret key (e.g. `"JBSW Y3DP EHPK 3PXP"`).
    pub secret: String,
    /// Whether the secret starts masked (`true`) or revealed (`false`). Defaults to `true`.
    #[props(default = true)]
    pub default_masked: bool,
    /// Additional attributes on the secret key container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Manual-entry 2FA/TOTP secret key display with built-in reveal/hide toggle.
#[component]
pub fn SecretKey(props: SecretKeyProps) -> Element {
    let mut masked = use_signal(|| props.default_masked);
    let display = if masked() {
        "•••• •••• •••• ••••".to_string()
    } else {
        props.secret.clone()
    };

    rsx! {
        div {
            "data-qr-secret-key": "true",
            ..props.attributes,
            code { "{display}" }
            button {
                r#type: "button",
                "data-qr-secret-toggle": "true",
                onclick: move |_| masked.set(!masked()),
                if masked() { "Reveal" } else { "Hide" }
            }
        }
    }
}

/// Props for [`Actions`].
#[derive(Props, Clone, PartialEq)]
pub struct ActionsProps {
    /// Additional attributes on the actions toolbar.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Action buttons (e.g. Copy payload, Download SVG, Refresh).
    pub children: Element,
}

/// Toolbar slot below the QR code for actions like Download SVG, Copy, or Refresh.
#[component]
pub fn Actions(props: ActionsProps) -> Element {
    rsx! {
        div {
            "data-qr-actions": "true",
            ..props.attributes,
            {props.children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qr_encoder_produces_valid_finder_patterns_and_svg() {
        let matrix = encode_qr_matrix(
            b"https://github.com/iamAhsanMalik/dioxus-ui",
            QrErrorCorrection::High,
        );
        assert!(matrix.size >= 21);
        // Top-left 7x7 finder outer ring must be dark
        assert!(matrix.get(0, 0));
        assert!(matrix.get(6, 0));
        assert!(matrix.get(0, 6));
        assert!(!matrix.get(1, 1));
        assert!(matrix.get(3, 3));

        #[component]
        fn App() -> Element {
            rsx! {
                Root {
                    value: "https://adoreka.pk/pay/INV-1042".to_string(),
                    level: QrErrorCorrection::High,
                    shape: QrShape::Rounded,
                    Frame {}
                    Overlay { "VLC" }
                    Caption { "Scan to stream" }
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains(r#"data-level="H""#));
        assert!(html.contains(r#"data-shape="rounded""#));
        assert!(html.contains(r#"role="img""#));
        assert!(html.contains("VLC"));
        assert!(html.contains("Scan to stream"));
    }

    #[test]
    fn qr_barcode_floating_timer_totp_and_locked_render_cleanly() {
        #[component]
        fn App() -> Element {
            rsx! {
                Root {
                    value: QrPayload::totp("Adoreka", "ahsan@adoreka.io", "JBSWY3DPEHPK3PXP"),
                    status: QrStatus::Locked,
                    expires_in_secs: Some(30),
                    total_secs: 30,
                    Frame {}
                    StatusOverlay {}
                    Timer {
                        style: QrTimerStyle::FloatingBadge,
                        radius: Some("12px".to_string()),
                        unit: "sec".to_string(),
                    }
                    Timer {
                        style: QrTimerStyle::Ring,
                        label: Some("Auto-rotates".to_string()),
                    }
                    Barcode { value: Some(ReadSignal::new(Signal::new("6204981204451908".to_string()))), show_value: true }
                    SecretKey { secret: "JBSW Y3DP EHPK 3PXP".to_string() }
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains(r#"data-status="locked""#));
        assert!(html.contains("Passcode Required"));
        assert!(html.contains("--dx-qr-timer-radius: 12px;"));
        assert!(html.contains("30s"));
        assert!(html.contains("Auto-rotates"));
        assert!(html.contains(r#"data-qr-barcode="true""#));
        assert!(html.contains("6204981204451908"));
        assert!(html.contains(r#"data-qr-secret-key="true""#));
    }

    #[test]
    fn qr_svg_export_and_low_timer_attributes_work() {
        let qr_svg = render_qr_svg(
            "https://github.com/iamAhsanMalik/dioxus-ui",
            QrErrorCorrection::High,
            196,
            2,
            QrShape::Rounded,
            "#0f172a",
            "#ffffff",
        );
        assert!(qr_svg.starts_with(r#"<svg xmlns="http://www.w3.org/2000/svg""#));
        assert!(qr_svg.contains(r#"rx="0.3""#));
        assert!(qr_svg.ends_with("</svg>"));

        let bc_svg = render_code128_svg("6204981204451908", 52, "#0f172a", "#ffffff");
        assert!(bc_svg.contains("Code128 Barcode"));
        assert!(bc_svg.ends_with("</svg>"));

        #[component]
        fn App() -> Element {
            rsx! {
                Root {
                    value: "duitnow://pay?token=6204981204451908".to_string(),
                    status: QrStatus::Locked,
                    expires_in_secs: Some(8),
                    total_secs: 60,
                    Frame {}
                    StatusOverlay {
                        passcode_placeholder: "PIN (1234)".to_string(),
                        unlock_label: "Verify".to_string(),
                    }
                    Timer { style: QrTimerStyle::FloatingBadge }
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains(r#"data-low="true""#));
        assert!(html.contains("PIN (1234)"));
        assert!(html.contains("Verify"));
    }
}
