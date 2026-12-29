use std::collections::HashMap;
use std::fs;

// Prices are held as integers scaled by 10^PRICE_DIGITS, so every
// qty * unit_price product and every sum is exact.
const PRICE_DIGITS: u32 = 12;
const PRICE_SCALE: i128 = 1_000_000_000_000; // 10^12
// Scaled units per cent.
const CENT_SCALE: i128 = PRICE_SCALE / 100; // 10^10

/// Parse a decimal number into an integer scaled by 10^PRICE_DIGITS.
fn parse_scaled(s: &str) -> Option<i128> {
    let s = s.trim();
    let (neg, body) = if let Some(r) = s.strip_prefix('-') {
        (true, r)
    } else if let Some(r) = s.strip_prefix('+') {
        (false, r)
    } else {
        (false, s)
    };
    let (ip, fp) = match body.find('.') {
        Some(i) => (&body[..i], &body[i + 1..]),
        None => (body, ""),
    };
    let int_val: i128 = if ip.is_empty() {
        0
    } else {
        if !ip.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        ip.parse().ok()?
    };
    if !fp.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut frac: i128 = 0;
    let mut count = 0;
    for b in fp.bytes().take(PRICE_DIGITS as usize) {
        frac = frac * 10 + (b - b'0') as i128;
        count += 1;
    }
    while count < PRICE_DIGITS {
        frac *= 10;
        count += 1;
    }
    let v = int_val.checked_mul(PRICE_SCALE)?.checked_add(frac)?;
    Some(if neg { -v } else { v })
}

/// Round a scaled amount to whole cents, half up.
fn round_cents(scaled: i128) -> i128 {
    (scaled + CENT_SCALE / 2).div_euclid(CENT_SCALE)
}

fn format_cents(cents: i128) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let a = cents.abs();
    format!("{}{}.{:02}", sign, a / 100, a % 100)
}

struct Agg {
    lines: u64,
    total: i128, // scaled by PRICE_SCALE
}

fn main() {
    let bytes = match fs::read("lines.csv") {
        Ok(b) => b,
        Err(_) => {
            println!("TOTAL,0,0.00");
            return;
        }
    };
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim_start_matches('\u{feff}');

    let mut vendors: HashMap<String, Agg> = HashMap::new();
    let mut total_lines: u64 = 0;
    let mut total_scaled: i128 = 0;
    let mut header_seen = false;

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if !header_seen {
            header_seen = true;
            // The first non-blank line is the header.
            if line.to_ascii_lowercase().starts_with("po,") {
                continue;
            }
        }
        let f: Vec<&str> = line.split(',').map(|x| x.trim()).collect();
        if f.len() < 6 {
            continue;
        }
        let vendor = f[2];
        let status = f[5];
        if status != "open" {
            continue;
        }
        let qty: i128 = match f[3].parse() {
            Ok(q) => q,
            Err(_) => match parse_scaled(f[3]) {
                Some(s) => s / PRICE_SCALE,
                None => continue,
            },
        };
        let price = match parse_scaled(f[4]) {
            Some(p) => p,
            None => continue,
        };
        let value = qty * price; // scaled by PRICE_SCALE

        let agg = vendors.entry(vendor.to_string()).or_insert(Agg { lines: 0, total: 0 });
        agg.lines += 1;
        agg.total += value;

        total_lines += 1;
        total_scaled += value;
    }

    let mut rows: Vec<(String, u64, i128)> = vendors
        .into_iter()
        .map(|(v, a)| (v, a.lines, a.total))
        .collect();
    rows.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));

    let mut out = String::new();
    for (v, n, t) in &rows {
        out.push_str(&format!("{},{},{}\n", v, n, format_cents(round_cents(*t))));
    }
    out.push_str(&format!(
        "TOTAL,{},{}\n",
        total_lines,
        format_cents(round_cents(total_scaled))
    ));
    print!("{}", out);
}
