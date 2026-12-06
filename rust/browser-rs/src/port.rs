//! The Rust port of `src/main/browser/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};

// ---- JS String / Regex / Truthiness Helpers --------------------------------------------------

fn is_js_whitespace(ch: char) -> bool {
    matches!(
        ch,
        '\u{0009}'..='\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    )
}

fn trim_js(s: &str) -> &str {
    s.trim_matches(is_js_whitespace)
}

fn is_js_ascii_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn is_truthy(val: Option<&Value>) -> bool {
    let Some(v) = val else {
        return false;
    };
    if crate::js::is_undefined(v) {
        return false;
    }
    if let Some(n) = crate::js::as_number(v) {
        return n != 0.0 && !n.is_nan();
    }
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

fn val_as_str(v: &Value) -> Option<&str> {
    v.as_str()
}

fn el_str_field<'a>(el: &'a Value, key: &str) -> &'a str {
    el.get(key).and_then(Value::as_str).unwrap_or("")
}

// ---- Pure Rust SHA-256 (RFC 6234) ------------------------------------------------------------

fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (i, word) in w.iter_mut().take(16).enumerate() {
            let off = i * 4;
            *word =
                u32::from_be_bytes([chunk[off], chunk[off + 1], chunk[off + 2], chunk[off + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0u8; 32];
    for (i, val) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&val.to_be_bytes());
    }
    out
}

// ---- Pure Rust WHATWG URL + RFC 3492 Punycode ------------------------------------------------

#[derive(Debug, Clone)]
struct ParsedUrl {
    protocol: String, // includes trailing ':'
    hostname: String,
    port: String,
    origin: String,
    pathname: String,
    href: String,
}

fn is_special_scheme(scheme: &str) -> bool {
    matches!(scheme, "http" | "https" | "ws" | "wss" | "ftp" | "file")
}

fn default_port(scheme: &str) -> Option<&'static str> {
    match scheme {
        "http" | "ws" => Some("80"),
        "https" | "wss" => Some("443"),
        "ftp" => Some("21"),
        _ => None,
    }
}

fn percent_decode_utf8(input: &str) -> Result<String, ()> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2]))
        {
            out.push((hi << 4) | lo);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).map_err(|_| ())
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn push_pct(out: &mut String, byte: u8) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    out.push('%');
    out.push(HEX[(byte >> 4) as usize] as char);
    out.push(HEX[(byte & 0x0F) as usize] as char);
}

fn percent_encode_str(input: &str, encode_byte: fn(u8) -> bool) -> String {
    let mut out = String::with_capacity(input.len());
    for &b in input.as_bytes() {
        if encode_byte(b) {
            push_pct(&mut out, b);
        } else {
            out.push(b as char);
        }
    }
    out
}

fn is_c0_or_gt_7e(b: u8) -> bool {
    b <= 0x1F || b >= 0x7F
}

fn encode_userinfo(b: u8) -> bool {
    is_c0_or_gt_7e(b)
        || matches!(
            b,
            b' ' | b'"'
                | b'#'
                | b'<'
                | b'>'
                | b'?'
                | b'`'
                | b'{'
                | b'}'
                | b'/'
                | b':'
                | b';'
                | b'='
                | b'@'
                | b'['
                | b'\\'
                | b']'
                | b'^'
                | b'|'
        )
}

fn encode_path(b: u8) -> bool {
    is_c0_or_gt_7e(b)
        || matches!(
            b,
            b' ' | b'"' | b'#' | b'<' | b'>' | b'?' | b'`' | b'{' | b'}'
        )
}

fn encode_query_special(b: u8) -> bool {
    is_c0_or_gt_7e(b) || matches!(b, b' ' | b'"' | b'#' | b'<' | b'>' | b'\'')
}

fn encode_query_nonspecial(b: u8) -> bool {
    is_c0_or_gt_7e(b) || matches!(b, b' ' | b'"' | b'#' | b'<' | b'>')
}

fn encode_fragment(b: u8) -> bool {
    is_c0_or_gt_7e(b) || matches!(b, b' ' | b'"' | b'<' | b'>' | b'`')
}

fn encode_opaque_path(b: u8) -> bool {
    is_c0_or_gt_7e(b)
}

fn is_forbidden_host_char(c: char) -> bool {
    matches!(
        c,
        '\0' | '\t'
            | '\n'
            | '\r'
            | ' '
            | '#'
            | '/'
            | ':'
            | '<'
            | '>'
            | '?'
            | '@'
            | '['
            | '\\'
            | ']'
            | '^'
            | '|'
    )
}

fn is_forbidden_domain_char(c: char) -> bool {
    is_forbidden_host_char(c) || c == '%' || (c as u32) <= 0x1F || (c as u32) == 0x7F
}

/// Minimal UTS #46 non-transitional mapping + NFC for common characters.
fn idna_map_char(ch: char, out: &mut String) -> Result<(), ()> {
    if ch == '\u{FEFF}'
        || ch == '\u{200B}'
        || ch == '\u{200C}'
        || ch == '\u{200D}'
        || ch == '\u{00AD}'
    {
        return Ok(());
    }
    if ch.is_ascii() {
        let lower = ch.to_ascii_lowercase();
        if is_forbidden_domain_char(lower) {
            return Err(());
        }
        out.push(lower);
        return Ok(());
    }
    if ch.is_whitespace() || ch.is_control() {
        return Err(());
    }
    // UTS #46 maps uppercase Greek Sigma unconditionally to lowercase sigma (not final sigma).
    if ch == '\u{03A3}' {
        out.push('\u{03C3}');
        return Ok(());
    }
    for lc in ch.to_lowercase() {
        out.push(lc);
    }
    Ok(())
}

/// Composes common NFD sequences (e.g. ASCII vowel + U+0300..U+0308) to NFC.
fn simple_nfc(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < chars.len() {
        if i + 1 < chars.len()
            && let Some(composed) = compose_pair(chars[i], chars[i + 1])
        {
            out.push(composed);
            i += 2;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn compose_pair(base: char, comb: char) -> Option<char> {
    match (base, comb) {
        ('a', '\u{0300}') => Some('à'),
        ('a', '\u{0301}') => Some('á'),
        ('a', '\u{0302}') => Some('â'),
        ('a', '\u{0303}') => Some('ã'),
        ('a', '\u{0308}') => Some('ä'),
        ('a', '\u{030A}') => Some('å'),
        ('c', '\u{0327}') => Some('ç'),
        ('e', '\u{0300}') => Some('è'),
        ('e', '\u{0301}') => Some('é'),
        ('e', '\u{0302}') => Some('ê'),
        ('e', '\u{0308}') => Some('ë'),
        ('i', '\u{0300}') => Some('ì'),
        ('i', '\u{0301}') => Some('í'),
        ('i', '\u{0302}') => Some('î'),
        ('i', '\u{0308}') => Some('ï'),
        ('n', '\u{0303}') => Some('ñ'),
        ('o', '\u{0300}') => Some('ò'),
        ('o', '\u{0301}') => Some('ó'),
        ('o', '\u{0302}') => Some('ô'),
        ('o', '\u{0303}') => Some('õ'),
        ('o', '\u{0308}') => Some('ö'),
        ('u', '\u{0300}') => Some('ù'),
        ('u', '\u{0301}') => Some('ú'),
        ('u', '\u{0302}') => Some('û'),
        ('u', '\u{0308}') => Some('ü'),
        ('y', '\u{0301}') => Some('ý'),
        ('y', '\u{0308}') => Some('ÿ'),
        _ => None,
    }
}

fn encode_punycode(label: &str) -> Result<String, ()> {
    const BASE: u32 = 36;
    const TMIN: u32 = 1;
    const TMAX: u32 = 26;
    const INITIAL_BIAS: u32 = 72;
    const INITIAL_N: u32 = 128;

    let chars: Vec<u32> = label.chars().map(|c| c as u32).collect();
    let mut output = String::from("xn--");
    let mut basic_count = 0usize;
    for &cp in &chars {
        if cp < 0x80 {
            output.push(char::from_u32(cp).ok_or(())?);
            basic_count += 1;
        }
    }
    let mut handled = basic_count;
    if basic_count > 0 {
        output.push('-');
    }

    let mut n = INITIAL_N;
    let mut delta: u32 = 0;
    let mut bias = INITIAL_BIAS;
    let total = chars.len();

    while handled < total {
        let mut min_cp = u32::MAX;
        for &cp in &chars {
            if cp >= n && cp < min_cp {
                min_cp = cp;
            }
        }
        let step = min_cp.checked_sub(n).ok_or(())?;
        delta = delta
            .checked_add(step.checked_mul((handled + 1) as u32).ok_or(())?)
            .ok_or(())?;
        n = min_cp;

        for &cp in &chars {
            if cp < n {
                delta = delta.checked_add(1).ok_or(())?;
            } else if cp == n {
                let mut q = delta;
                let mut k = BASE;
                loop {
                    let t = if k <= bias {
                        TMIN
                    } else if k >= bias + TMAX {
                        TMAX
                    } else {
                        k - bias
                    };
                    if q < t {
                        break;
                    }
                    let digit = t + (q - t) % (BASE - t);
                    output.push(punycode_digit(digit));
                    q = (q - t) / (BASE - t);
                    k += BASE;
                }
                output.push(punycode_digit(q));
                bias = adapt_bias(delta, handled + 1, handled == basic_count);
                delta = 0;
                handled += 1;
            }
        }
        delta = delta.checked_add(1).ok_or(())?;
        n = n.checked_add(1).ok_or(())?;
    }

    Ok(output)
}

fn punycode_digit(d: u32) -> char {
    if d < 26 {
        (b'a' + d as u8) as char
    } else {
        (b'0' + (d - 26) as u8) as char
    }
}

fn adapt_bias(mut delta: u32, num_points: usize, first_time: bool) -> u32 {
    delta = if first_time { delta / 700 } else { delta / 2 };
    delta += delta / (num_points as u32);
    let mut k = 0;
    while delta > ((36 - 1) * 26) / 2 {
        delta /= 36 - 1;
        k += 36;
    }
    k + ((36 - 1 + 1) * delta) / (delta + 38)
}

fn parse_ipv4_number(part: &str) -> Option<u32> {
    if part.is_empty() {
        return None;
    }
    if let Some(hex) = part.strip_prefix("0x").or_else(|| part.strip_prefix("0X")) {
        if hex.is_empty() {
            return Some(0);
        }
        return u32::from_str_radix(hex, 16).ok();
    }
    if part.starts_with('0') && part.len() > 1 {
        return u32::from_str_radix(&part[1..], 8).ok();
    }
    part.parse::<u32>().ok()
}

fn try_parse_ipv4(host: &str) -> Result<Option<String>, ()> {
    let mut parts: Vec<&str> = host.split('.').collect();
    if parts.last() == Some(&"") {
        if parts.len() == 1 {
            return Ok(None);
        }
        parts.pop();
    }
    if parts.len() > 4 {
        return Ok(None);
    }
    let Some(last) = parts.last() else {
        return Ok(None);
    };
    if parse_ipv4_number(last).is_none() {
        return Ok(None);
    }
    let mut numbers = Vec::with_capacity(parts.len());
    for part in parts {
        let Some(n) = parse_ipv4_number(part) else {
            return Err(());
        };
        numbers.push(n);
    }
    for &n in &numbers[..numbers.len() - 1] {
        if n > 255 {
            return Err(());
        }
    }
    let last_n = *numbers.last().unwrap_or(&0);
    let max_last = 256u64.pow((5 - numbers.len()) as u32);
    if (last_n as u64) >= max_last {
        return Err(());
    }
    let mut ipv4: u32 = last_n;
    for (idx, &n) in numbers[..numbers.len() - 1].iter().enumerate() {
        ipv4 += n << (8 * (3 - idx));
    }
    Ok(Some(format!(
        "{}.{}.{}.{}",
        (ipv4 >> 24) & 0xFF,
        (ipv4 >> 16) & 0xFF,
        (ipv4 >> 8) & 0xFF,
        ipv4 & 0xFF
    )))
}

fn parse_ipv6(input: &str) -> Result<String, ()> {
    let mut pieces = [0u16; 8];
    let mut piece_index = 0usize;
    let mut compress: Option<usize> = None;
    let bytes = input.as_bytes();
    let mut pointer = 0usize;

    if bytes.starts_with(b"::") {
        pointer = 2;
        piece_index = 1;
        compress = Some(1);
    } else if bytes.starts_with(b":") {
        return Err(());
    }

    while pointer < bytes.len() {
        if piece_index == 8 {
            return Err(());
        }
        if bytes[pointer] == b':' {
            if compress.is_some() {
                return Err(());
            }
            pointer += 1;
            piece_index += 1;
            compress = Some(piece_index);
            continue;
        }
        let mut value: u32 = 0;
        let mut len = 0usize;
        while len < 4 && pointer < bytes.len() && bytes[pointer].is_ascii_hexdigit() {
            value = value * 16 + (hex_val(bytes[pointer]).unwrap_or(0) as u32);
            pointer += 1;
            len += 1;
        }
        if pointer < bytes.len() && bytes[pointer] == b'.' {
            if len == 0 {
                return Err(());
            }
            pointer -= len;
            if piece_index > 6 {
                return Err(());
            }
            let ipv4_str = &input[pointer..];
            let segs: Vec<&str> = ipv4_str.split('.').collect();
            if segs.len() != 4 {
                return Err(());
            }
            let mut octets = [0u8; 4];
            for (i, seg) in segs.iter().enumerate() {
                if seg.is_empty() || (seg.len() > 1 && seg.starts_with('0')) {
                    return Err(());
                }
                octets[i] = seg.parse::<u8>().map_err(|_| ())?;
            }
            pieces[piece_index] = u16::from_be_bytes([octets[0], octets[1]]);
            pieces[piece_index + 1] = u16::from_be_bytes([octets[2], octets[3]]);
            piece_index += 2;
            break;
        }
        if len == 0 {
            return Err(());
        }
        pieces[piece_index] = value as u16;
        piece_index += 1;
        if pointer < bytes.len() {
            if bytes[pointer] != b':' {
                return Err(());
            }
            pointer += 1;
            if pointer == bytes.len() {
                return Err(());
            }
        }
    }

    if let Some(comp) = compress {
        let mut swaps = piece_index - comp;
        piece_index = 7;
        while piece_index != 0 && swaps > 0 {
            pieces.swap(piece_index, comp + swaps - 1);
            piece_index -= 1;
            swaps -= 1;
        }
    } else if piece_index != 8 {
        return Err(());
    }

    // RFC 5952 longest zero run
    let (mut best_start, mut best_len) = (None, 1usize);
    let mut cur_start: Option<usize> = None;
    let mut cur_len = 0usize;
    for (i, &p) in pieces.iter().enumerate() {
        if p == 0 {
            if cur_start.is_none() {
                cur_start = Some(i);
                cur_len = 1;
            } else {
                cur_len += 1;
            }
            if cur_len > best_len {
                best_len = cur_len;
                best_start = cur_start;
            }
        } else {
            cur_start = None;
            cur_len = 0;
        }
    }

    let mut out = String::from("[");
    let mut ignore_zero = false;
    for (i, &p) in pieces.iter().enumerate() {
        if ignore_zero && p == 0 {
            continue;
        }
        ignore_zero = false;
        if best_start == Some(i) {
            out.push_str("::");
            ignore_zero = true;
            continue;
        }
        out.push_str(&format!("{p:x}"));
        if i != 7 {
            out.push(':');
        }
    }
    out.push(']');
    Ok(out)
}

fn parse_domain(host: &str) -> Result<String, ()> {
    let decoded = percent_decode_utf8(host)?;
    let mut mapped = String::with_capacity(decoded.len());
    for ch in decoded.chars() {
        let ch = match ch {
            '。' | '．' | '｡' => '.',
            other => other,
        };
        idna_map_char(ch, &mut mapped)?;
    }
    let normalized = simple_nfc(&mapped);
    let mut out_labels = Vec::new();
    for label in normalized.split('.') {
        if label.is_ascii() {
            out_labels.push(label.to_string());
        } else {
            out_labels.push(encode_punycode(label)?);
        }
    }
    let ascii_domain = out_labels.join(".");
    if ascii_domain.is_empty() {
        return Err(());
    }
    for ch in ascii_domain.chars() {
        if is_forbidden_domain_char(ch) {
            return Err(());
        }
    }
    if let Some(ipv4) = try_parse_ipv4(&ascii_domain)? {
        return Ok(ipv4);
    }
    Ok(ascii_domain)
}

fn parse_host(raw_host: &str, special: bool) -> Result<String, ()> {
    if raw_host.starts_with('[') {
        if !raw_host.ends_with(']') {
            return Err(());
        }
        return parse_ipv6(&raw_host[1..raw_host.len() - 1]);
    }
    if !special {
        for ch in raw_host.chars() {
            if is_forbidden_host_char(ch) {
                return Err(());
            }
        }
        return Ok(percent_encode_str(raw_host, encode_path));
    }
    parse_domain(raw_host)
}

fn resolve_path_segments(raw_path: &str, special: bool) -> String {
    let mut segments: Vec<String> = Vec::new();
    let trimmed = if let Some(rest) = raw_path.strip_prefix('/') {
        rest
    } else if special && let Some(rest) = raw_path.strip_prefix('\\') {
        rest
    } else {
        raw_path
    };
    if trimmed.is_empty() {
        return "/".to_string();
    }
    let parts: Vec<&str> = trimmed
        .split(|c| c == '/' || (special && c == '\\'))
        .collect();
    let last_idx = parts.len() - 1;
    let mut trailing_slash = false;
    for (idx, seg) in parts.into_iter().enumerate() {
        let is_last = idx == last_idx;
        if seg == "." || seg.eq_ignore_ascii_case("%2e") {
            if is_last {
                trailing_slash = true;
            }
            continue;
        }
        if seg == ".."
            || seg.eq_ignore_ascii_case(".%2e")
            || seg.eq_ignore_ascii_case("%2e.")
            || seg.eq_ignore_ascii_case("%2e%2e")
        {
            segments.pop();
            if is_last {
                trailing_slash = true;
            }
            continue;
        }
        if is_last && seg.is_empty() {
            trailing_slash = true;
            continue;
        }
        segments.push(percent_encode_str(seg, encode_path));
    }

    if segments.is_empty() {
        "/".to_string()
    } else if trailing_slash {
        format!("/{}/", segments.join("/"))
    } else {
        format!("/{}", segments.join("/"))
    }
}

fn parse_whatwg_url(input: &str) -> Result<ParsedUrl, ()> {
    let trimmed = input.trim_matches(|c: char| (c as u32) <= 0x20);
    let cleaned: String = trimmed
        .chars()
        .filter(|&c| !matches!(c, '\t' | '\n' | '\r'))
        .collect();

    let colon = cleaned.find(':').ok_or(())?;
    let raw_scheme = &cleaned[..colon];
    if raw_scheme.is_empty()
        || !raw_scheme.as_bytes()[0].is_ascii_alphabetic()
        || !raw_scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
    {
        return Err(());
    }
    let scheme = raw_scheme.to_ascii_lowercase();
    let protocol = format!("{scheme}:");
    let special = is_special_scheme(&scheme);
    let mut rest = &cleaned[colon + 1..];

    // Split fragment and query first? In WHATWG state machine, authority ends at '/', '\', '?', '#'.
    if special {
        // Special schemes (non-file): skip leading '/' or '\'
        rest = rest.trim_start_matches(['/', '\\']);
        let auth_end = rest.find(['/', '\\', '?', '#']).unwrap_or(rest.len());
        let authority = &rest[..auth_end];
        let tail = &rest[auth_end..];

        let (userinfo_raw, hostport) = match authority.rfind('@') {
            Some(at) => (Some(&authority[..at]), &authority[at + 1..]),
            None => (None, authority),
        };
        if hostport.is_empty() {
            return Err(());
        }

        let (raw_host, raw_port) = if hostport.starts_with('[') {
            let close = hostport.find(']').ok_or(())?;
            let after = &hostport[close + 1..];
            if after.is_empty() {
                (hostport, None)
            } else if let Some(p) = after.strip_prefix(':') {
                (hostport[..=close].as_ref(), Some(p))
            } else {
                return Err(());
            }
        } else if let Some(c) = hostport.rfind(':') {
            (&hostport[..c], Some(&hostport[c + 1..]))
        } else {
            (hostport, None)
        };

        let hostname = parse_host(raw_host, true)?;
        let port = if let Some(p) = raw_port {
            if p.is_empty() {
                String::new()
            } else {
                if !p.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(());
                }
                let p_num: u16 = p.parse().map_err(|_| ())?;
                let p_str = p_num.to_string();
                if default_port(&scheme) == Some(p_str.as_str()) {
                    String::new()
                } else {
                    p_str
                }
            }
        } else {
            String::new()
        };

        let (path_raw, query_raw, frag_raw) = split_path_query_frag(tail);
        let pathname = resolve_path_segments(path_raw, true);

        let mut href = format!("{scheme}://");
        if let Some(ui) = userinfo_raw {
            if let Some(c) = ui.find(':') {
                href.push_str(&percent_encode_str(&ui[..c], encode_userinfo));
                let pw = &ui[c + 1..];
                if !pw.is_empty() {
                    href.push(':');
                    href.push_str(&percent_encode_str(pw, encode_userinfo));
                }
            } else {
                href.push_str(&percent_encode_str(ui, encode_userinfo));
            }
            href.push('@');
        }
        href.push_str(&hostname);
        if !port.is_empty() {
            href.push(':');
            href.push_str(&port);
        }
        href.push_str(&pathname);
        if let Some(q) = query_raw {
            href.push('?');
            href.push_str(&percent_encode_str(q, encode_query_special));
        }
        if let Some(f) = frag_raw {
            href.push('#');
            href.push_str(&percent_encode_str(f, encode_fragment));
        }

        let origin = if matches!(scheme.as_str(), "http" | "https" | "ws" | "wss" | "ftp") {
            if port.is_empty() {
                format!("{scheme}://{hostname}")
            } else {
                format!("{scheme}://{hostname}:{port}")
            }
        } else {
            "null".to_string()
        };

        Ok(ParsedUrl {
            protocol,
            hostname,
            port,
            origin,
            pathname,
            href,
        })
    } else if let Some(after_slashes) = rest.strip_prefix("//") {
        let auth_end = after_slashes
            .find(['/', '?', '#'])
            .unwrap_or(after_slashes.len());
        let authority = &after_slashes[..auth_end];
        let tail = &after_slashes[auth_end..];
        let (userinfo_raw, hostport) = match authority.rfind('@') {
            Some(at) => (Some(&authority[..at]), &authority[at + 1..]),
            None => (None, authority),
        };
        let (raw_host, raw_port) = if hostport.starts_with('[') {
            let close = hostport.find(']').ok_or(())?;
            let after = &hostport[close + 1..];
            if after.is_empty() {
                (hostport, None)
            } else if let Some(p) = after.strip_prefix(':') {
                (&hostport[..=close], Some(p))
            } else {
                return Err(());
            }
        } else if let Some(c) = hostport.rfind(':') {
            (&hostport[..c], Some(&hostport[c + 1..]))
        } else {
            (hostport, None)
        };
        if raw_host.is_empty() && (userinfo_raw.is_some() || raw_port.is_some()) {
            return Err(());
        }
        let hostname = if raw_host.is_empty() {
            String::new()
        } else {
            parse_host(raw_host, false)?
        };
        let port = if let Some(p) = raw_port {
            if p.is_empty() {
                String::new()
            } else {
                if !p.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(());
                }
                p.parse::<u16>().map_err(|_| ())?.to_string()
            }
        } else {
            String::new()
        };
        let (path_raw, query_raw, frag_raw) = split_path_query_frag(tail);
        let pathname = if path_raw.is_empty() {
            String::new()
        } else {
            resolve_path_segments(path_raw, false)
        };
        let mut href = format!("{scheme}://");
        if let Some(ui) = userinfo_raw {
            href.push_str(&percent_encode_str(ui, encode_userinfo));
            href.push('@');
        }
        href.push_str(&hostname);
        if !port.is_empty() {
            href.push(':');
            href.push_str(&port);
        }
        href.push_str(&pathname);
        if let Some(q) = query_raw {
            href.push('?');
            href.push_str(&percent_encode_str(q, encode_query_nonspecial));
        }
        if let Some(f) = frag_raw {
            href.push('#');
            href.push_str(&percent_encode_str(f, encode_fragment));
        }
        Ok(ParsedUrl {
            protocol,
            hostname,
            port,
            origin: "null".to_string(),
            pathname,
            href,
        })
    } else {
        // Opaque path (e.g. `about:blank`)
        let (path_raw, query_raw, frag_raw) = split_path_query_frag(rest);
        let pathname = percent_encode_str(path_raw, encode_opaque_path);
        let mut href = format!("{scheme}:{pathname}");
        if let Some(q) = query_raw {
            href.push('?');
            href.push_str(&percent_encode_str(q, encode_query_nonspecial));
        }
        if let Some(f) = frag_raw {
            href.push('#');
            href.push_str(&percent_encode_str(f, encode_fragment));
        }
        Ok(ParsedUrl {
            protocol,
            hostname: String::new(),
            port: String::new(),
            origin: "null".to_string(),
            pathname,
            href,
        })
    }
}

fn split_path_query_frag(tail: &str) -> (&str, Option<&str>, Option<&str>) {
    let (before_frag, frag) = match tail.find('#') {
        Some(idx) => (&tail[..idx], Some(&tail[idx + 1..])),
        None => (tail, None),
    };
    let (path, query) = match before_frag.find('?') {
        Some(idx) => (&before_frag[..idx], Some(&before_frag[idx + 1..])),
        None => (before_frag, None),
    };
    (path, query, frag)
}

// ---- Ported Functions ------------------------------------------------------------------------

/// Port of `isYouTubePage` (`src/main/browser/ad-block-page-refresh.ts:3`).
pub fn is_you_tube_page(url: String) -> Result<bool, String> {
    let Ok(parsed) = parse_whatwg_url(&url) else {
        return Ok(false);
    };
    if parsed.protocol != "http:" && parsed.protocol != "https:" {
        return Ok(false);
    }
    let h = parsed.hostname.as_str();
    let matched = h == "youtube.com"
        || h == "youtube-nocookie.com"
        || h.ends_with(".youtube.com")
        || h.ends_with(".youtube-nocookie.com");
    Ok(matched)
}

/// Port of `parseSemanticSnapshot` (`src/main/browser/browser-agent.ts:233`).
pub fn parse_semantic_snapshot(value: Value) -> Result<Value, String> {
    if !value.is_object() && !value.is_array() {
        return Err("Browser semantic snapshot returned no data".to_string());
    }
    let Some(obj) = value.as_object() else {
        return Err("Browser semantic snapshot has an invalid shape".to_string());
    };
    let rev_ok = obj.get("revision").is_some_and(|r| {
        if let Some(n) = crate::js::as_number(r) {
            n.is_finite() && n.fract() == 0.0
        } else {
            false
        }
    });
    let url_ok = obj.get("url").is_some_and(|u| u.is_string());
    let elements_ok = obj.get("elements").is_some_and(|e| e.is_array());
    if !rev_ok || !url_ok || !elements_ok {
        return Err("Browser semantic snapshot has an invalid shape".to_string());
    }
    Ok(value)
}

/// Port of `findComposerElement` (`src/main/browser/browser-agent.ts:255`).
pub fn find_composer_element(snapshot: Value) -> Result<Option<Value>, String> {
    let Some(elements) = snapshot.get("elements").and_then(Value::as_array) else {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'filter')".to_string(),
        );
    };
    let mut candidates: Vec<(&Value, i32)> = Vec::new();
    for el in elements {
        if is_truthy(el.get("disabled")) || is_truthy(el.get("sensitive")) {
            continue;
        }
        let tag = el_str_field(el, "tag");
        if tag == "input" {
            continue;
        }
        let editable = el.get("editable") == Some(&Value::Bool(true));
        let role = el_str_field(el, "role");
        if !(editable || tag == "textarea" || (role == "textbox" && tag != "button")) {
            continue;
        }
        let label =
            format!("{} {}", el_str_field(el, "name"), el_str_field(el, "text")).to_lowercase();
        let mut score = 0;
        if editable {
            score += 4;
        }
        if tag == "textarea" {
            score += 3;
        }
        if role == "textbox" {
            score += 2;
        }
        if [
            "ask gemini",
            "enter a prompt",
            "prompt",
            "message",
            "ask anything",
            "type a message",
        ]
        .iter()
        .any(|p| label.contains(p))
        {
            score += 5;
        }
        if ["search", "filter", "find", "rename", "title"]
            .iter()
            .any(|p| label.contains(p))
        {
            score -= 6;
        }
        candidates.push((el, score));
    }
    candidates.sort_by_key(|a| std::cmp::Reverse(a.1));
    Ok(candidates.into_iter().next().map(|(el, _)| el.clone()))
}

fn is_send_button_label(label: &str) -> bool {
    let lower = label.to_ascii_lowercase();
    if lower.contains("stop")
        || lower.contains("attach")
        || lower.contains("upload")
        || lower.contains("voice")
        || lower.contains("microphone")
        || lower.contains("cancel")
            && lower
                .split_ascii_whitespace()
                .collect::<Vec<_>>()
                .windows(2)
                .any(|w| w == ["cancel", "send"])
    {
        // Note: check `/cancel\s+send/i` accurately with JS whitespace
    }
    // Check negative pattern: /cancel\s+send|stop|attach|upload|voice|microphone/i
    if lower.contains("stop")
        || lower.contains("attach")
        || lower.contains("upload")
        || lower.contains("voice")
        || lower.contains("microphone")
        || has_two_words_js_ws(label, "cancel", "send")
    {
        return false;
    }
    // Check positive pattern: /^(send(?:\s+message|\s+prompt)?|submit)(?:\b|$)/i
    let rest = if lower.starts_with("send") {
        let after = &label[4..];
        let ws_len: usize = after
            .chars()
            .take_while(|c| is_js_whitespace(*c))
            .map(char::len_utf8)
            .sum();
        if ws_len > 0 {
            let after_ws = &after[ws_len..];
            let after_ws_lower = after_ws.to_ascii_lowercase();
            if after_ws_lower.starts_with("message") {
                &after_ws[7..]
            } else if after_ws_lower.starts_with("prompt") {
                &after_ws[6..]
            } else {
                after
            }
        } else {
            after
        }
    } else if lower.starts_with("submit") {
        &label[6..]
    } else {
        return false;
    };
    rest.is_empty() || !is_js_ascii_word(rest.as_bytes()[0])
}

fn has_two_words_js_ws(s: &str, w1: &str, w2: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    let mut start = 0;
    while let Some(pos) = lower[start..].find(w1) {
        let after_w1 = start + pos + w1.len();
        let ws_len: usize = s[after_w1..]
            .chars()
            .take_while(|c| is_js_whitespace(*c))
            .map(char::len_utf8)
            .sum();
        if ws_len > 0 && lower[after_w1 + ws_len..].starts_with(w2) {
            return true;
        }
        start = after_w1;
    }
    false
}

/// Port of `findSendButtonElement` (`src/main/browser/browser-agent.ts:277`).
pub fn find_send_button_element(snapshot: Value) -> Result<Option<Value>, String> {
    let Some(elements) = snapshot.get("elements").and_then(Value::as_array) else {
        return Err("TypeError: Cannot read properties of undefined (reading 'find')".to_string());
    };
    for el in elements {
        if is_truthy(el.get("disabled")) {
            continue;
        }
        if el_str_field(el, "role") != "button" && el_str_field(el, "tag") != "button" {
            continue;
        }
        let raw_label = if is_truthy(el.get("name")) {
            el_str_field(el, "name")
        } else {
            el_str_field(el, "text")
        };
        let label = trim_js(raw_label);
        if label.is_empty() {
            continue;
        }
        if is_send_button_label(label) {
            return Ok(Some(el.clone()));
        }
    }
    Ok(None)
}

/// Port of `findCloseAttachmentElements` (`src/main/browser/browser-agent.ts:288`).
pub fn find_close_attachment_elements(snapshot: Value) -> Result<Vec<Value>, String> {
    let Some(elements) = snapshot.get("elements").and_then(Value::as_array) else {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'filter')".to_string(),
        );
    };
    let mut out = Vec::new();
    for el in elements {
        if is_truthy(el.get("disabled")) {
            continue;
        }
        if el_str_field(el, "role") != "button" && el_str_field(el, "tag") != "button" {
            continue;
        }
        let raw_label = if is_truthy(el.get("name")) {
            el_str_field(el, "name")
        } else {
            el_str_field(el, "text")
        };
        let label = trim_js(raw_label);
        if matches_exact_two_words_ci(label, &["close", "remove"], "attachment") {
            out.push(el.clone());
        }
    }
    Ok(out)
}

fn matches_exact_two_words_ci(s: &str, firsts: &[&str], second: &str) -> bool {
    let mut matched_first = None;
    for f in firsts {
        if s.len() >= f.len() && s[..f.len()].eq_ignore_ascii_case(f) {
            matched_first = Some(&s[f.len()..]);
            break;
        }
    }
    let Some(after_first) = matched_first else {
        return false;
    };
    let ws_len: usize = after_first
        .chars()
        .take_while(|c| is_js_whitespace(*c))
        .map(char::len_utf8)
        .sum();
    if ws_len == 0 {
        return false;
    }
    after_first[ws_len..].eq_ignore_ascii_case(second)
}

/// Port of `findNewChatElement` (`src/main/browser/browser-agent.ts:298`).
pub fn find_new_chat_element(snapshot: Value) -> Result<Option<Value>, String> {
    let Some(elements) = snapshot.get("elements").and_then(Value::as_array) else {
        return Err("TypeError: Cannot read properties of undefined (reading 'find')".to_string());
    };
    for el in elements {
        if is_truthy(el.get("disabled")) {
            continue;
        }
        let role = el_str_field(el, "role");
        let tag = el_str_field(el, "tag");
        if role != "button" && role != "link" && tag != "button" && tag != "a" {
            continue;
        }
        let raw_label = if is_truthy(el.get("name")) {
            el_str_field(el, "name")
        } else {
            el_str_field(el, "text")
        };
        let label = trim_js(raw_label);
        if matches_new_chat_label(label) {
            return Ok(Some(el.clone()));
        }
    }
    Ok(None)
}

fn matches_new_chat_label(label: &str) -> bool {
    let lower = label.to_ascii_lowercase();
    let tail = if lower.starts_with("new chat") {
        &label[8..]
    } else if lower.starts_with("start a new chat") || lower.starts_with("new conversation") {
        &label[16..]
    } else {
        return false;
    };
    tail.is_empty() || !is_js_ascii_word(tail.as_bytes()[0])
}

/// Port of `analyzeBrowserExtensionManifest` (`src/main/browser/browser-extension-compatibility.ts:59`).
pub fn analyze_browser_extension_manifest(manifest: Value) -> Result<Value, String> {
    if manifest.is_null() || crate::js::is_undefined(&manifest) {
        return Err("TypeError: Cannot convert undefined or null to object".to_string());
    }
    const DOC_PERMS: &[&str] = &[
        "management",
        "scripting",
        "storage",
        "tabs",
        "webRequest",
        "webRequestBlocking",
    ];
    const VERIFIED_PERMS: &[&str] = &["declarativeNetRequest"];
    const KNOWN_KEYS: &[&str] = &[
        "name",
        "version",
        "author",
        "permissions",
        "content_scripts",
        "default_locale",
        "devtools_page",
        "short_name",
        "host_permissions",
        "manifest_version",
        "background",
        "minimum_chrome_version",
        "declarative_net_request",
        "description",
        "icons",
        "homepage_url",
        "update_url",
        "key",
        "action",
        "browser_action",
        "page_action",
    ];

    let mut notes: Vec<String> = Vec::new();
    let mv = manifest
        .get("manifest_version")
        .and_then(crate::js::as_number);
    if mv != Some(2.0) && mv != Some(3.0) {
        notes.push("Manifest version is not MV2 or MV3.".to_string());
    }

    let permissions: Vec<String> = manifest
        .get("permissions")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|v| val_as_str(v).map(str::to_string))
                .collect()
        })
        .unwrap_or_default();

    let mut unknown_perms: Vec<String> = permissions
        .iter()
        .filter(|p| {
            let is_host = *p == "<all_urls>" || p.contains("://") || p.starts_with("*://");
            !is_host && !DOC_PERMS.contains(&p.as_str()) && !VERIFIED_PERMS.contains(&p.as_str())
        })
        .cloned()
        .collect();
    if !unknown_perms.is_empty() {
        sort_unique_utf16(&mut unknown_perms);
        notes.push(format!(
            "Electron does not document support for permission APIs: {}.",
            unknown_perms.join(", ")
        ));
    }

    let keys: Vec<String> = match &manifest {
        Value::Object(map) => map.keys().cloned().collect(),
        Value::Array(arr) => (0..arr.len()).map(|i| i.to_string()).collect(),
        Value::String(s) => (0..s.encode_utf16().count())
            .map(|i| i.to_string())
            .collect(),
        _ => Vec::new(),
    };
    let mut functional_keys: Vec<String> = keys
        .into_iter()
        .filter(|k| !KNOWN_KEYS.contains(&k.as_str()))
        .collect();
    if !functional_keys.is_empty() {
        sort_unique_utf16(&mut functional_keys);
        notes.push(format!(
            "Manifest features outside Electron's documented extension subset: {}.",
            functional_keys.join(", ")
        ));
    }

    if !permissions.iter().any(|p| p == "tabs") {
        notes.push("ND cannot hide open tab URLs and titles from this extension: Electron returns them from chrome.tabs.query without the tabs permission.".to_string());
    }

    let action = [
        manifest.get("action"),
        manifest.get("browser_action"),
        manifest.get("page_action"),
    ]
    .into_iter()
    .flatten()
    .find(|v| v.is_object());

    if let Some(act) = action {
        if let Some(dp) = act.get("default_popup").and_then(Value::as_str)
            && !trim_js(dp).is_empty()
        {
            notes.push("Action popup is hosted by ND inside the built-in browser; chrome.action itself is not claimed as a supported Electron API.".to_string());
        } else {
            notes.push("Extension action has no default popup; chrome.action.onClicked is not hosted by ND yet.".to_string());
        }
    }

    let limited = notes.iter().any(|n| {
        n.starts_with("Electron does not document support")
            || n.starts_with("Manifest features outside")
            || n.starts_with("Manifest version is not")
            || n.starts_with("MV3 background service workers are treated as provisional")
            || n.starts_with("Extension action has no default popup")
    });
    let status = if limited { "limited" } else { "compatible" };
    Ok(json!({ "status": status, "notes": notes }))
}

fn sort_unique_utf16(values: &mut Vec<String>) {
    values.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    values.dedup();
}

/// Port of `seedForProfile` (`src/main/browser/browser-safe-mode.ts:135`).
pub fn seed_for_profile(profile_id: String) -> Result<f64, String> {
    let input = format!("nd-browser-safe-mode-v1:{profile_id}");
    let digest = sha256(input.as_bytes());
    let val = u32::from_le_bytes([digest[0], digest[1], digest[2], digest[3]]);
    Ok(if val == 0 { 1.0 } else { val as f64 })
}

const MULTI_PART_SUFFIXES: &[&str] = &[
    "co.uk", "org.uk", "ac.uk", "gov.uk", "net.uk", "sch.uk", "co.jp", "ne.jp", "or.jp", "go.jp",
    "ac.jp", "com.au", "net.au", "org.au", "edu.au", "gov.au", "co.nz", "net.nz", "org.nz",
    "govt.nz", "co.in", "net.in", "org.in", "gen.in", "firm.in", "ind.in", "co.za", "org.za",
    "web.za", "com.br", "net.br", "org.br", "com.mx", "org.mx", "gob.mx", "com.cn", "net.cn",
    "org.cn", "gov.cn", "edu.cn", "com.hk", "org.hk", "net.hk", "gov.hk", "edu.hk", "com.sg",
    "net.sg", "org.sg", "gov.sg", "edu.sg", "com.tr", "net.tr", "org.tr", "gov.tr", "com.tw",
    "org.tw", "gov.tw", "edu.tw", "co.kr", "or.kr", "ne.kr", "go.kr", "com.ar", "net.ar", "org.ar",
    "com.co", "net.co", "nom.co",
];

const TRACKER_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "google-analytics.com",
    "googletagmanager.com",
    "adservice.google.com",
    "analytics.google.com",
    "googleoptimize.com",
    "facebook.net",
    "an.facebook.com",
    "connect.facebook.net",
    "scorecardresearch.com",
    "quantserve.com",
    "quantcount.com",
    "criteo.com",
    "criteo.net",
    "taboola.com",
    "outbrain.com",
    "zemanta.com",
    "hotjar.com",
    "hotjar.io",
    "fullstory.com",
    "mouseflow.com",
    "crazyegg.com",
    "clicktale.net",
    "mixpanel.com",
    "amplitude.com",
    "segment.com",
    "segment.io",
    "segmentcdn.com",
    "adnxs.com",
    "rubiconproject.com",
    "pubmatic.com",
    "openx.net",
    "casalemedia.com",
    "33across.com",
    "sharethrough.com",
    "indexww.com",
    "mediamath.com",
    "mathtag.com",
    "amazon-adsystem.com",
    "adsrvr.org",
    "bidswitch.net",
    "teads.tv",
    "smartadserver.com",
    "spotxchange.com",
    "spotx.tv",
    "moatads.com",
    "chartbeat.com",
    "parsely.com",
    "appsflyer.com",
    "adjust.com",
    "singular.net",
    "kochava.com",
    "mc.yandex.com",
    "mc.yandex.ru",
    "yandex.ru/metrika",
    "bat.bing.com",
    "analytics.tiktok.com",
];

/// Port of `registrableSite` (`src/main/browser/browser-safe-mode.ts:140`).
pub fn registrable_site(value: Option<String>) -> Result<Option<String>, String> {
    let Some(raw) = value else {
        return Ok(None);
    };
    if raw.is_empty() {
        return Ok(None);
    }
    let Ok(url) = parse_whatwg_url(&raw) else {
        return Ok(None);
    };
    if url.protocol != "http:" && url.protocol != "https:" {
        return Ok(None);
    }
    let host = url
        .hostname
        .to_ascii_lowercase()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_string();
    if host.is_empty() || is_dotted_ipv4(&host) || host.contains(':') {
        return Ok(Some(host));
    }
    let labels: Vec<&str> = host.split('.').filter(|s| !s.is_empty()).collect();
    if labels.len() <= 2 {
        return Ok(Some(host));
    }
    let last_two = format!("{}.{}", labels[labels.len() - 2], labels[labels.len() - 1]);
    if MULTI_PART_SUFFIXES.contains(&last_two.as_str()) && labels.len() >= 3 {
        return Ok(Some(format!("{}.{last_two}", labels[labels.len() - 3])));
    }
    Ok(Some(last_two))
}

fn is_dotted_ipv4(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    parts.len() == 4
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

/// Port of `requestOrigin` (`src/main/browser/browser-safe-mode.ts:158`).
pub fn request_origin(value: Option<String>) -> Result<Option<String>, String> {
    let Some(raw) = value else {
        return Ok(None);
    };
    if raw.is_empty() {
        return Ok(None);
    }
    let Ok(url) = parse_whatwg_url(&raw) else {
        return Ok(None);
    };
    if url.protocol != "http:" && url.protocol != "https:" {
        return Ok(None);
    }
    Ok(Some(url.origin.to_ascii_lowercase()))
}

/// Port of `isThirdPartyRequest` (`src/main/browser/browser-safe-mode.ts:169`).
pub fn is_third_party_request(
    initiator_url: Option<String>,
    target_url: String,
) -> Result<bool, String> {
    let initiator = registrable_site(initiator_url)?;
    let target = registrable_site(Some(target_url))?;
    Ok(match (initiator, target) {
        (Some(i), Some(t)) => !i.is_empty() && !t.is_empty() && i != t,
        _ => false,
    })
}

/// Port of `isTrackerUrl` (`src/main/browser/browser-safe-mode.ts:175`).
pub fn is_tracker_url(value: String) -> Result<bool, String> {
    let Some(site) = registrable_site(Some(value.clone()))? else {
        return Ok(false);
    };
    if site.is_empty() {
        return Ok(false);
    }
    let Ok(parsed) = parse_whatwg_url(&value) else {
        return Ok(false);
    };
    let host = parsed.hostname.to_ascii_lowercase();
    Ok(TRACKER_DOMAINS.iter().any(|domain| {
        host == *domain
            || host.ends_with(&format!(".{domain}"))
            || value.contains(&format!("/{domain}/"))
    }))
}

/// Port of `shouldBlockTrackerRequest` (`src/main/browser/browser-safe-mode.ts:187`).
pub fn should_block_tracker_request(input: Value) -> Result<bool, String> {
    if input.is_null() || crate::js::is_undefined(&input) {
        return Err("TypeError: Cannot read properties of null/undefined".to_string());
    }
    if input.get("resourceType").and_then(Value::as_str) == Some("mainFrame") {
        return Ok(false);
    }
    let initiator = input
        .get("initiatorUrl")
        .and_then(Value::as_str)
        .map(str::to_string);
    let url = input
        .get("url")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_default();
    if !is_third_party_request(initiator, url.clone())? {
        return Ok(false);
    }
    is_tracker_url(url)
}

/// Port of `privacyRequestHeaders` (`src/main/browser/browser-safe-mode.ts:193`).
pub fn privacy_request_headers(input: Value) -> Result<Value, String> {
    if input.is_null() || crate::js::is_undefined(&input) {
        return Err("TypeError: Cannot read properties of null/undefined".to_string());
    }
    let mut headers: Map<String, Value> = match input.get("requestHeaders") {
        Some(Value::Object(map)) => map.clone(),
        _ => Map::new(),
    };
    let initiator = input
        .get("initiatorUrl")
        .and_then(Value::as_str)
        .map(str::to_string);
    let target = input
        .get("targetUrl")
        .and_then(Value::as_str)
        .map(str::to_string);

    let third_party = match &target {
        Some(t) => is_third_party_request(initiator.clone(), t.clone())?,
        None => false,
    };
    let init_origin = request_origin(initiator)?;
    let target_origin = request_origin(target)?;
    let cross_origin = init_origin.is_some() && init_origin != target_origin;

    if third_party {
        for key in ["cookie", "referer"] {
            if let Some(actual) = headers.keys().find(|k| k.to_lowercase() == key).cloned() {
                headers.shift_remove(&actual);
            }
        }
    } else if cross_origin
        && let Some(actual) = headers
            .keys()
            .find(|k| k.to_lowercase() == "referer")
            .cloned()
    {
        headers.shift_remove(&actual);
    }

    headers.insert("DNT".to_string(), Value::String("1".to_string()));
    headers.insert("Sec-GPC".to_string(), Value::String("1".to_string()));
    Ok(Value::Object(headers))
}

/// Port of `sanitizeBrowserUserAgent` (`src/main/browser/browser-url.ts:4`).
pub fn sanitize_browser_user_agent(user_agent: String) -> Result<String, String> {
    let mut out = String::with_capacity(user_agent.len());
    let chars: Vec<(usize, char)> = user_agent.char_indices().collect();
    let mut idx = 0usize;
    let mut last_copied = 0usize;

    while idx < chars.len() {
        if !is_js_whitespace(chars[idx].1) {
            idx += 1;
            continue;
        }
        let ws_start = chars[idx].0;
        let mut j = idx;
        while j < chars.len() && is_js_whitespace(chars[j].1) {
            j += 1;
        }
        if j < chars.len() {
            let byte_pos = chars[j].0;
            if user_agent
                .get(byte_pos..byte_pos + "electron/".len())
                .is_some_and(|s| s.eq_ignore_ascii_case("electron/"))
            {
                let mut k = j + "electron/".len();
                // Advance until whitespace or end; note "electron/" is 9 ASCII chars (1 char each).
                while k < chars.len() && !is_js_whitespace(chars[k].1) {
                    k += 1;
                }
                let match_end = if k < chars.len() {
                    chars[k].0
                } else {
                    user_agent.len()
                };
                out.push_str(&user_agent[last_copied..ws_start]);
                last_copied = match_end;
                idx = k;
                continue;
            }
        }
        idx = j;
    }
    out.push_str(&user_agent[last_copied..]);
    let trimmed = trim_js(&out);
    if trimmed.is_empty() {
        Ok(user_agent)
    } else {
        Ok(trimmed.to_string())
    }
}

fn is_loopback_host_prefix(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    let rest = if lower.starts_with("localhost") || lower.starts_with("127.0.0.1") {
        &s[9..]
    } else if lower.starts_with("[::1]") {
        &s[5..]
    } else {
        return false;
    };
    let rest = if let Some(after_colon) = rest.strip_prefix(':') {
        let digits: usize = after_colon
            .bytes()
            .take_while(|b| b.is_ascii_digit())
            .count();
        if digits == 0 {
            return false;
        }
        &after_colon[digits..]
    } else {
        rest
    };
    rest.is_empty() || matches!(rest.as_bytes()[0], b'/' | b'?' | b'#')
}

fn is_domain_with_port_prefix(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut i = 0usize;
    let mut dot_groups = 0usize;
    loop {
        let start = i;
        while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'-') {
            i += 1;
        }
        if i == start {
            return false;
        }
        if i < bytes.len() && bytes[i] == b'.' {
            dot_groups += 1;
            i += 1;
            continue;
        }
        break;
    }
    if dot_groups == 0 || i >= bytes.len() || bytes[i] != b':' {
        return false;
    }
    i += 1;
    let port_start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == port_start {
        return false;
    }
    i == bytes.len() || matches!(bytes[i], b'/' | b'?' | b'#')
}

fn match_explicit_protocol(s: &str) -> Option<&str> {
    let bytes = s.as_bytes();
    if bytes.is_empty() || !bytes[0].is_ascii_alphabetic() {
        return None;
    }
    let mut i = 1usize;
    while i < bytes.len()
        && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'+' | b'-' | b'.'))
    {
        i += 1;
    }
    if i < bytes.len() && bytes[i] == b':' {
        Some(&s[..i])
    } else {
        None
    }
}

/// Port of `normalizeBrowserUrl` (`src/main/browser/browser-url.ts:14`).
pub fn normalize_browser_url(input: String) -> Result<String, String> {
    let trimmed = trim_js(&input);
    if trimmed.is_empty() {
        return Ok("about:blank".to_string());
    }
    let candidate = if is_loopback_host_prefix(trimmed) {
        format!("http://{trimmed}")
    } else if is_domain_with_port_prefix(trimmed) {
        format!("https://{trimmed}")
    } else if match_explicit_protocol(trimmed).is_some_and(|p| {
        p.eq_ignore_ascii_case("http")
            || p.eq_ignore_ascii_case("https")
            || p.eq_ignore_ascii_case("about")
    }) {
        trimmed.to_string()
    } else if let Some(protocol) = match_explicit_protocol(trimmed) {
        return Err(format!(
            "Unsupported browser protocol: {}:",
            protocol.to_ascii_lowercase()
        ));
    } else {
        format!("https://{trimmed}")
    };

    let Ok(parsed) = parse_whatwg_url(&candidate) else {
        return Err("TypeError: Invalid URL".to_string());
    };
    if parsed.protocol != "http:" && parsed.protocol != "https:" && parsed.href != "about:blank" {
        return Err(format!("Unsupported browser protocol: {}", parsed.protocol));
    }
    Ok(parsed.href)
}

/// Port of `isAllowedBrowserUrl` (`src/main/browser/browser-url.ts:36`).
pub fn is_allowed_browser_url(value: String) -> Result<bool, String> {
    let Ok(parsed) = parse_whatwg_url(&value) else {
        return Ok(false);
    };
    Ok(parsed.protocol == "http:" || parsed.protocol == "https:" || parsed.href == "about:blank")
}

/// Port of `isNavigationAbortedError` (`src/main/browser/browser-url.ts:51`).
pub fn is_navigation_aborted_error(error: Value) -> Result<bool, String> {
    if !error.is_object() && !error.is_array() {
        return Ok(false);
    }
    if error.get("errno").and_then(crate::js::as_number) == Some(-3.0) {
        return Ok(true);
    }
    if error.get("code").and_then(Value::as_str) == Some("ERR_ABORTED") {
        return Ok(true);
    }
    if let Some(msg) = error.get("message").and_then(Value::as_str)
        && (contains_ascii_word_exact(msg, "ERR_ABORTED") || msg.contains("(-3)"))
    {
        return Ok(true);
    }
    Ok(false)
}

fn contains_ascii_word_exact(haystack: &str, word: &str) -> bool {
    let h = haystack.as_bytes();
    let w = word.as_bytes();
    if h.len() < w.len() {
        return false;
    }
    for i in 0..=(h.len() - w.len()) {
        if &h[i..i + w.len()] == w {
            let left_ok = i == 0 || !is_js_ascii_word(h[i - 1]);
            let right_ok = i + w.len() == h.len() || !is_js_ascii_word(h[i + w.len()]);
            if left_ok && right_ok {
                return true;
            }
        }
    }
    false
}

/// Port of `guardExpression` (`src/main/browser/page-driver.ts:47`).
pub fn guard_expression(
    expression: String,
    allowed_origins: Vec<String>,
) -> Result<String, String> {
    if allowed_origins.is_empty() {
        return Ok(expression);
    }
    let origins_json = serde_json::to_string(&allowed_origins).map_err(|e| e.to_string())?;
    Ok(format!(
        "(() => {{\n    const allowed = {origins_json};\n    if (!allowed.includes(location.origin)) throw new Error(\"ND_WRONG_PAGE:\" + location.origin);\n    return ({expression});\n  }})()"
    ))
}

const CHATGPT_DOM_TURNS_SCRIPT: &str = r#"
  const isHiddenChatGptNode = (el) => {
    if (!el || typeof window === 'undefined' || typeof window.getComputedStyle !== 'function') return false;
    let cur = el;
    while (cur && cur.nodeType === 1) {
      if (cur.hidden || cur.getAttribute?.('aria-hidden') === 'true') return true;
      const style = window.getComputedStyle(cur);
      if (style.display === 'none' || style.visibility === 'hidden') return true;
      cur = cur.parentElement;
    }
    return false;
  };

  const serializeChatGptDomNode = (node) => {
    if (!node) return '';
    if (node.nodeType === 3) return node.nodeValue || '';
    if (node.nodeType !== 1) return '';

    const tag = (node.tagName || '').toLowerCase();
    if (tag === 'script' || tag === 'style' || tag === 'noscript' || tag === 'template' || tag === 'svg') return '';

    const className = typeof node.className === 'string' ? node.className : (node.getAttribute?.('class') || '');
    if (/\b(?:sr-only|visually-hidden|turn-action-controls)\b/i.test(className)) return '';
    if (node.hasAttribute?.('data-conversation-role')) return '';
    if (/^h[1-6]$/i.test(tag) && /^(?:You said|ChatGPT said):?/i.test((node.textContent || '').trim())) return '';

    const mdCopy = node.getAttribute?.('data-markdown-copy');
    if (mdCopy === 'exclude') return '';

    if (node.getAttribute?.('data-code-block') === 'true' || mdCopy === 'code-block') {
      const header = node.querySelector?.('[data-markdown-copy="exclude"]');
      const langRaw = (header?.textContent || '').trim().split(/\s+/)[0] || '';
      const lang = /^[a-zA-Z0-9_+-]+$/.test(langRaw) ? langRaw.toLowerCase() : '';
      const sourceEl = node.querySelector?.('[data-code-block-source="true"], code, pre');
      const codeText = (sourceEl?.textContent || '').replace(/\r\n/g, '\n').trimEnd();
      return '\n\n```' + lang + '\n' + codeText + '\n```\n\n';
    }

    const hasNestedImg = Boolean(node.querySelector?.('img'));
    if (tag === 'button' && !hasNestedImg) return '';

    const classList = className.trim().split(/\s+/);
    const isCaption = classList.includes('caption') || tag === 'figcaption';
    if (node.getAttribute?.('aria-hidden') === 'true' && !hasNestedImg && !isCaption) return '';

    const serializeChildren = (parent) => {
      let result = '';
      const children = parent.childNodes || [];
      for (let i = 0; i < children.length; i++) {
        result += serializeChatGptDomNode(children[i]);
      }
      return result;
    };

    if (tag === 'img') {
      const parentClass = typeof node.parentElement?.className === 'string'
        ? node.parentElement.className
        : (node.parentElement?.getAttribute?.('class') || '');
      let src = node.currentSrc || node.src || node.getAttribute?.('src') || node.getAttribute?.('data-src') || '';
      if (node.closest?.('[data-testid="chatgpt-citation"]') || /\bFavicon-/i.test(parentClass) || /(?:faviconV2|google\.com\/s2\/favicons)/i.test(src)) {
        return '';
      }
      if (src.startsWith('blob:') && node.complete && node.naturalWidth > 0 && typeof document !== 'undefined') {
        if (node.__ndCachedSrc === src && typeof node.__ndCachedDataUrl === 'string') {
          src = node.__ndCachedDataUrl;
        } else {
          try {
            const origSrc = src;
            const maxDim = 1280;
            let w = node.naturalWidth;
            let h = node.naturalHeight;
            if (w > maxDim || h > maxDim) {
              const scale = maxDim / Math.max(w, h);
              w = Math.max(1, Math.round(w * scale));
              h = Math.max(1, Math.round(h * scale));
            }
            const canvas = document.createElement('canvas');
            canvas.width = w;
            canvas.height = h;
            const ctx = canvas.getContext('2d');
            if (ctx) {
              ctx.drawImage(node, 0, 0, w, h);
              let dataUrl = '';
              if (w * h > 262144) {
                dataUrl = canvas.toDataURL('image/webp', 0.85);
              }
              if (!dataUrl || !dataUrl.startsWith('data:image/')) {
                dataUrl = canvas.toDataURL('image/png');
              }
              if (dataUrl && dataUrl.startsWith('data:image/')) {
                src = dataUrl;
                node.__ndCachedSrc = origSrc;
                node.__ndCachedDataUrl = dataUrl;
              }
            }
          } catch {}
        }
      }
      const alt = (node.alt || node.getAttribute?.('alt') || node.getAttribute?.('title') || 'Image').trim();
      if (src && /^(?:https?:\/\/|data:image\/|blob:)/i.test(src)) {
        const safeSrc = src.replace(/\(/g, '%28').replace(/\)/g, '%29');
        const cleanAlt = alt.replace(/[\[\]\r\n]/g, ' ').trim();
        const imgMd = '![' + cleanAlt + '](' + safeSrc + ')';
        const inAnchor = Boolean(node.closest?.('a[href]'));
        return inAnchor ? imgMd : '\n\n' + imgMd + '\n\n';
      }
      return '';
    }

    if (isCaption) {
      const text = serializeChildren(node).replace(/\s+/g, ' ').trim();
      return text ? '\n*' + text + '*\n' : '';
    }

    if (tag === 'a') {
      const href = (node.href || node.getAttribute?.('href') || '').trim();
      const childText = serializeChildren(node).trim();
      if (!href || !/^https?:\/\//i.test(href)) return childText;
      const safeHref = href.replace(/\(/g, '%28').replace(/\)/g, '%29');

      const imgMatch = childText.match(/^!\[([^\]]*)\]\(([^)]+)\)$/);
      if (imgMatch) {
        return '[![' + imgMatch[1] + '](' + imgMatch[2] + ')](' + safeHref + ')';
      }

      const imgPrefixMatch = childText.match(/^(!\[[^\]]*\]\([^)]+\))\s*(.*)$/);
      if (imgPrefixMatch) {
        const innerImg = imgPrefixMatch[1].match(/^!\[([^\]]*)\]\(([^)]+)\)$/);
        const rest = imgPrefixMatch[2]?.trim();
        if (innerImg) {
          const linkedImg = '[![' + innerImg[1] + '](' + innerImg[2] + ')](' + safeHref + ')';
          if (!rest || rest.toLowerCase() === innerImg[1].toLowerCase()) return linkedImg;
          return linkedImg + ' [' + rest.replace(/[\[\]]/g, '') + '](' + safeHref + ')';
        }
      }

      if (childText) return '[' + childText.replace(/[\[\]]/g, '') + '](' + safeHref + ')';
      const title = (node.getAttribute?.('title') || '').trim();
      if (title) return '[' + title.replace(/[\[\]]/g, '') + '](' + safeHref + ')';
      return '';
    }

    if (tag === 'table') {
      const rows = Array.from(node.querySelectorAll?.('tr') || []);
      if (rows.length === 0) return serializeChildren(node);
      const mdRows = [];
      for (let r = 0; r < rows.length; r++) {
        const cells = Array.from(rows[r].querySelectorAll?.('th, td') || []);
        if (cells.length === 0) continue;
        const cellTexts = cells.map((c) => serializeChildren(c).replace(/\s*\n\s*/g, ' ').replace(/\|/g, '\\|').trim());
        mdRows.push('| ' + cellTexts.join(' | ') + ' |');
        if (r === 0) {
          mdRows.push('| ' + cells.map(() => '---').join(' | ') + ' |');
        }
      }
      return mdRows.length > 0 ? '\n\n' + mdRows.join('\n') + '\n\n' : '';
    }

    if (tag === 'pre') {
      const codeEl = node.querySelector?.('code');
      const codeText = codeEl ? (codeEl.textContent || '') : (node.textContent || '');
      const codeClass = (codeEl && codeEl.className) || className || '';
      const langMatch = typeof codeClass === 'string' ? codeClass.match(/language-([a-zA-Z0-9_-]+)/) : null;
      const lang = langMatch ? langMatch[1] : '';
      return '\n\n```' + lang + '\n' + codeText.replace(/\r\n/g, '\n').trimEnd() + '\n```\n\n';
    }

    if (tag === 'code') {
      const text = (node.textContent || '').replace(/\r\n/g, '\n');
      return '`' + text + '`';
    }

    if (/^h[1-6]$/.test(tag)) {
      const level = Math.min(parseInt(tag.slice(1), 10) || 1, 3);
      const text = serializeChildren(node).trim();
      return text ? '\n\n' + '#'.repeat(level) + ' ' + text + '\n\n' : '';
    }

    if (tag === 'strong' || tag === 'b') {
      const text = serializeChildren(node).trim();
      return text ? '**' + text + '**' : '';
    }

    if (tag === 'em' || tag === 'i') {
      const text = serializeChildren(node).trim();
      return text ? '*' + text + '*' : '';
    }

    if (tag === 'ul' || tag === 'ol') {
      return '\n' + serializeChildren(node) + '\n';
    }

    if (tag === 'li') {
      const text = serializeChildren(node).trim();
      return text ? '\n- ' + text : '';
    }

    if (tag === 'blockquote') {
      const text = serializeChildren(node).trim();
      return text ? '\n> ' + text + '\n' : '';
    }

    if (tag === 'p') {
      const text = serializeChildren(node).trim();
      return text ? '\n\n' + text + '\n\n' : '';
    }

    if (tag === 'br') return '\n';
    if (tag === 'hr') return '\n\n---\n\n';
    if (tag === 'div' || tag === 'section' || tag === 'article' || tag === 'figure') {
      return '\n' + serializeChildren(node) + '\n';
    }

    return serializeChildren(node);
  };

  const serializeChatGptDomRoot = (root) => {
    if (!root) return '';
    if (!root.childNodes || root.childNodes.length === 0) {
      return (root.innerText || root.textContent || '').trim();
    }
    const raw = serializeChatGptDomNode(root);
    return raw
      .replace(/[ \t]+/g, ' ')
      .replace(/ *\n */g, '\n')
      .replace(/\n{3,}/g, '\n\n')
      .trim();
  };

  const readChatGptDomTurns = ({ legacyFallback = false } = {}) => {
    let nodes = Array.from(document.querySelectorAll('[data-testid^="conversation-turn-"], [data-conversation-transcript] [data-message-role], [data-message-role="user"], [data-message-role="assistant"]'))
      .filter((el) => !isHiddenChatGptNode(el));
    const headingRoles = new Map();
    if (legacyFallback && !nodes.length) {
      nodes = Array.from(document.querySelectorAll('[data-message-author-role="user"], [data-message-author-role="assistant"]'))
        .filter((el) => !isHiddenChatGptNode(el));
    }
    if (legacyFallback && !nodes.length) {
      const headings = Array.from(document.querySelectorAll('main h1, main h2, main h3, main h4, main h5, main h6, main [role="heading"]'))
        // Accessible role headings ("You said:", "ChatGPT said:") can themselves
        // carry the hidden attribute inside a visible turn; only skip headings
        // inside a hidden ancestor workspace.
        .filter((el) => !isHiddenChatGptNode(el.parentElement));
      const roleHeadings = headings.filter(el => /^(?:You said|ChatGPT said):?/i.test(el.textContent?.trim() || ''));
      for (const heading of roleHeadings) {
        const hRole = /^You said/i.test(heading.textContent?.trim() || '') ? 'user' : 'assistant';
        let root = heading.parentElement;
        let lastSingleRoot = null;
        let matched = false;
        while (root && roleHeadings.filter(el => root.contains(el)).length === 1) {
          lastSingleRoot = root;
          const text = root.innerText?.trim() || '';
          if ((text && text !== heading.textContent?.trim()) || root.querySelector?.('img, [data-testid="generated-image-gallery"]')) {
            nodes.push(root);
            headingRoles.set(root, hRole);
            matched = true;
            break;
          }
          root = root.parentElement;
        }
        if (!matched && lastSingleRoot) {
          const scope = lastSingleRoot.closest?.('[data-talvt-turn-state], [data-turn-key]');
          if (scope?.querySelector?.('img, [data-testid="generated-image-gallery"]')) {
            nodes.push(lastSingleRoot);
            headingRoles.set(lastSingleRoot, hRole);
          }
        }
      }
    }
    // Legacy turns can contain a transcript-role node. Keep the outer turn once.
    const outerNodes = nodes.filter((node) => !nodes.some((other) => other !== node && other.contains?.(node)));
    let scrolledPendingSlot = false;
    return outerNodes.flatMap((node) => {
      const messageRole = node.getAttribute('data-message-role');
      const declared = node.getAttribute('data-turn') || node.getAttribute('data-message-author-role') || messageRole;
      const owned = node.querySelector('[data-message-author-role], [data-message-role]');
      const ownedRole = owned?.getAttribute('data-message-author-role') || owned?.getAttribute('data-message-role');
      const role = declared || ownedRole || headingRoles.get(node);
      if (role !== 'user' && role !== 'assistant') return [];
      // An explicit turn role owns the turn even if a nested node claims another role.
      const root = owned && (!declared || ownedRole === role) ? owned : node;
      const turnScope = (role === 'assistant' && node.closest?.('[data-talvt-turn-state], [data-turn-key]')) || node;
      const copy = node.querySelector('button[data-testid="copy-turn-action-button"], button[aria-label="Copy response"]') !== null
        || (legacyFallback && (
          node.querySelector('button[aria-label="Copy"]') !== null
          || node.querySelector('button[aria-label="Copy image"]') !== null
          || (turnScope !== node && turnScope.querySelector?.('.turn-action-controls button[aria-label="Copy"], .turn-action-controls button[aria-label="Copy image"], button[data-testid="copy-turn-action-button"], button[aria-label="Copy response"]') !== null)
        ));
      const imageSlots = role === 'assistant'
        ? Array.from((turnScope.querySelectorAll?.('[data-testid="generated-image-gallery"], .group\\/generated-image-preview') || root.querySelectorAll?.('[data-testid="generated-image-gallery"], .group\\/generated-image-preview')) || [])
        : [];
      const imagesPending = imageSlots.some((slot) => {
        const img = slot.querySelector?.('img');
        const src = img ? (img.currentSrc || img.src || img.getAttribute?.('src') || img.getAttribute?.('data-src') || '') : '';
        if (!src || (img && img.complete === false)) {
          if (!scrolledPendingSlot) {
            scrolledPendingSlot = true;
            slot.scrollIntoView?.({ block: 'center' });
          }
          return true;
        }
        return false;
      });
      const transcriptRoot = root.getAttribute('data-message-role') ? root : messageRole ? node : undefined;
      // Guest transcripts mark completion on the turn itself; signed-in turns
      // still require the scoped Copy action.
      const markedComplete = (transcriptRoot ?? node).hasAttribute?.('data-message-complete') === true;
      const complete = role === 'assistant' && !imagesPending && (markedComplete || (copy && !transcriptRoot));
      let text = serializeChatGptDomRoot(root);
      if (role === 'assistant' && turnScope !== root && typeof turnScope.querySelectorAll === 'function') {
        const extraImgs = Array.from(turnScope.querySelectorAll('img')).filter((img) =>
          !root.contains?.(img)
          && !img.closest?.('[data-chatgpt-search-unit-key*=":user"], [data-content-search-unit-key*=":user"], [data-user-message-bubble], [data-message-author-role="user"], [data-turn="user"]')
        );
        for (const extraImg of extraImgs) {
          const extraMd = serializeChatGptDomNode(extraImg).trim();
          if (extraMd && !text.includes(extraMd)) {
            text = text ? extraMd + '\n\n' + text : extraMd;
          }
        }
      }
      return [{ node, root, role, complete, imagesPending, text }];
    });
  };
"#;

/// Port of `translatePageReadScript` (`src/main/browser/translate-page-reader.ts:5`).
pub fn translate_page_read_script(provider: Value) -> Result<String, String> {
    let Some(provider_str) = provider.as_str() else {
        return Err("Unsupported translation provider".to_string());
    };
    if !matches!(provider_str, "google" | "chatgpt" | "gemini") {
        return Err("Unsupported translation provider".to_string());
    }
    let provider_json = serde_json::to_string(provider_str).map_err(|e| e.to_string())?;
    Ok(format!(
        r#"(() => {{
    {CHATGPT_DOM_TURNS_SCRIPT}
    const provider = {provider_json};
    const url = location.href;
    const expected = {{ google: 'https://translate.google.com', chatgpt: 'https://chatgpt.com', gemini: 'https://gemini.google.com' }}[provider];
    const challenge = location.hostname === 'consent.google.com' || location.pathname.includes('/sorry/') || /verify you are human|checking your browser|just a moment/i.test(document.title) || Boolean(document.querySelector('#challenge-form, #captcha-form, .g-recaptcha, iframe[src*="challenges.cloudflare.com"]'));
    const loginRequired = location.hostname === 'accounts.google.com' || location.pathname.includes('/auth/');
    if (location.origin !== expected || challenge || loginRequired) return {{ url, challenge, loginRequired }};
    const visible = (node) => node && node.getBoundingClientRect().width > 0 && node.getBoundingClientRect().height > 0 && getComputedStyle(node).visibility !== 'hidden' && getComputedStyle(node).display !== 'none';
    const select = (selector, root = document) => Array.from(root.querySelectorAll(selector)).filter(visible);
    const label = (node) => (node.getAttribute('aria-label') || node.getAttribute('title') || node.innerText || '').trim();
    const buttons = select('button');
    const authAction = (node) => /^(?:(?:log|sign) in|create(?: an)? account|continue with (?:phone|email|google|apple|microsoft))(?:\b|$)/i.test(label(node));
    // An authentication modal can cover a still-visible background composer.
    // Inspect only visible dialog controls/credential fields, never prompt text.
    const authDialog = provider !== 'google' && select('dialog, [role="dialog"], [aria-modal="true"]').some((dialog) => {{
      const controls = select('button, a, [role="button"]', dialog);
      const credentialField = select('input[type="tel"], input[type="email"], input[type="password"], input[autocomplete="tel"], input[autocomplete="email"], input[autocomplete="username"], input[name*="phone" i], input[placeholder*="phone" i]', dialog).length > 0;
      const accountHeading = select('h1, h2, [role="heading"]', dialog).some((node) => /^(?:(?:log|sign) in|create(?: an)? account)(?:\b|$)/i.test(label(node)));
      return controls.some(authAction) && (credentialField || accountHeading)
        || credentialField && accountHeading && controls.some((node) => /^continue$/i.test(label(node)));
    }});
    if (authDialog) return {{ url, loginRequired: true }};
    let text = '';
    let pending = false;
    let complete = provider === 'google';
    if (provider === 'google') {{
      text = select('span[jsname="W297wb"]').map((node) => node.textContent || '').join(' ');
    }} else {{
      const assistantTurn = provider === 'chatgpt' ? readChatGptDomTurns().filter((turn) => turn.role === 'assistant').at(-1) : undefined;
      const selector = provider === 'chatgpt'
        ? '.markdown, [data-message-content], [class~="prose"], [data-assistant-markdown]'
        : 'model-response-content message-content .markdown, .model-response-text message-content .markdown';
      // A response wrapper may have no layout box (for example display:contents)
      // while its paragraphs remain rendered. Keep the check inside the known
      // assistant response; a prompt/body text match never supplies output.
      const responseRoot = provider === 'chatgpt' ? assistantTurn?.root : document;
      const candidates = [
        ...(provider === 'chatgpt' && responseRoot?.matches?.(selector) ? [responseRoot] : []),
        ...Array.from(responseRoot?.querySelectorAll(selector) || [])
      ].filter((node) => {{
        const style = getComputedStyle(node);
        return style.visibility !== 'hidden' && style.display !== 'none'
          && (visible(node) || Array.from(node.children || []).some(visible));
      }});
      // Keep complete outer content containers. Picking the final nested prose
      // node loses earlier paragraphs; joining nested matches duplicates text.
      const outerContent = candidates.filter((node) => !candidates.some((other) => other !== node && other.contains?.(node)));
      const response = outerContent.at(-1);
      text = provider === 'chatgpt'
        ? outerContent.map((node) => node.innerText || '').filter(Boolean).join('\n\n')
        : response?.innerText || '';
      // A stopped/stalled stream must not become success just because its text
      // stays unchanged. Both providers expose a Stop control during generation.
      pending = buttons.some((node) => /^stop(?:\b|$)/i.test(label(node)) || node.getAttribute('data-testid') === 'stop-button' || node.getAttribute('data-test-id') === 'stop-button')
        || select('[data-is-streaming="true"], [data-is-generating="true"]', response?.parentElement || document).length > 0;
      if (response && provider === 'chatgpt') {{
        complete = assistantTurn.complete && select('button', assistantTurn.node).some((node) => node.getAttribute('data-testid') === 'copy-turn-action-button' || label(node) === 'Copy response');
      }} else if (response) {{
        // Gemini's observed completed response has a Copy action; its prompt
        // toolbar says Copy prompt and must never certify an assistant response.
        complete = buttons.some((node) => /^copy(?: response)?$/i.test(label(node)));
      }}
    }}
    const editor = select('textarea, [contenteditable="true"], [role="textbox"]');
    const signIn = buttons.some(authAction) || select('a').some(authAction);
    if (text.length > 100000) return {{ url, error: 'The provider response is too long to return. Read the complete translation in the ND browser.' }};
    return {{ url, text, pending, complete, loginRequired: provider !== 'google' && editor.length === 0 && signIn }};
  }})()"#
    ))
}

/// Port of `assertLoopbackSocketUrl` (`src/main/browser/visible-cdp-connection.ts:170`).
pub fn assert_loopback_socket_url(value: String, port: f64) -> Result<String, String> {
    let Ok(parsed) = parse_whatwg_url(&value) else {
        return Err("ND visible browser returned an invalid CDP socket URL".to_string());
    };
    let loopback = parsed.hostname == "127.0.0.1"
        || parsed.hostname == "localhost"
        || parsed.hostname == "[::1]";
    let port_str = if port.is_nan() {
        "NaN".to_string()
    } else if port.is_infinite() {
        if port.is_sign_positive() {
            "Infinity".to_string()
        } else {
            "-Infinity".to_string()
        }
    } else if port == 0.0 {
        "0".to_string()
    } else {
        port.to_string()
    };
    if parsed.protocol != "ws:"
        || !loopback
        || parsed.port != port_str
        || !parsed.pathname.starts_with("/devtools/page/")
    {
        return Err("ND visible browser CDP socket is not on ND's loopback endpoint".to_string());
    }
    Ok(parsed.href)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn youtube_page_matches_expected_hosts() {
        assert!(is_you_tube_page("https://www.youtube.com/watch?v=1".into()).unwrap());
        assert!(is_you_tube_page("https://youtube-nocookie.com/embed/1".into()).unwrap());
        assert!(!is_you_tube_page("https://notyoutube.com/".into()).unwrap());
        assert!(!is_you_tube_page("ftp://youtube.com/".into()).unwrap());
    }

    #[test]
    fn normalize_browser_url_handles_protocols_and_punycode() {
        assert_eq!(normalize_browser_url("  ".into()).unwrap(), "about:blank");
        assert_eq!(
            normalize_browser_url("localhost:3000/test".into()).unwrap(),
            "http://localhost:3000/test"
        );
        assert_eq!(
            normalize_browser_url("example.com:8443/app".into()).unwrap(),
            "https://example.com:8443/app"
        );
        assert_eq!(
            normalize_browser_url("😀hello".into()).unwrap(),
            "https://xn--hello-y224d/"
        );
        assert!(normalize_browser_url("ftp://example.com".into()).is_err());
    }

    #[test]
    fn safe_mode_helpers_behave_as_expected() {
        assert_ne!(seed_for_profile("default".into()).unwrap(), 0.0);
        assert_eq!(
            registrable_site(Some("https://sub.example.co.uk/path".into())).unwrap(),
            Some("example.co.uk".into())
        );
        assert!(
            is_third_party_request(
                Some("https://app.example.com".into()),
                "https://cdn.doubleclick.net/pixel".into()
            )
            .unwrap()
        );
        assert!(
            should_block_tracker_request(json!({
                "url": "https://www.google-analytics.com/analytics.js",
                "initiatorUrl": "https://example.com/",
                "resourceType": "script"
            }))
            .unwrap()
        );
    }

    #[test]
    fn loopback_socket_url_validates_port_and_path() {
        assert_eq!(
            assert_loopback_socket_url("ws://127.0.0.1:9222/devtools/page/abc".into(), 9222.0)
                .unwrap(),
            "ws://127.0.0.1:9222/devtools/page/abc"
        );
        assert!(
            assert_loopback_socket_url("ws://example.com:9222/devtools/page/abc".into(), 9222.0)
                .is_err()
        );
    }
}
