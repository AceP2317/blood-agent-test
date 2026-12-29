use std::collections::HashMap;
use std::io::Write;

/// Parses a decimal with up to four places into ten-thousandths.
fn parse_price(s: &str) -> i128 {
    let (neg, s) = match s.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, s.strip_prefix('+').unwrap_or(s)),
    };
    let (whole, frac) = s.split_once('.').unwrap_or((s, ""));
    let mut value: i128 = if whole.is_empty() {
        0
    } else {
        whole.parse().expect("bad unit_price")
    };
    let mut digits = frac.bytes();
    for _ in 0..4 {
        let d = digits.next().unwrap_or(b'0');
        assert!(d.is_ascii_digit(), "bad unit_price");
        value = value * 10 + i128::from(d - b'0');
    }
    if neg {
        -value
    } else {
        value
    }
}

/// Formats ten-thousandths with two decimal places, half a cent rounding up.
fn money(v: i128) -> String {
    let cents = (v + 50).div_euclid(100);
    let sign = if cents < 0 { "-" } else { "" };
    let abs = cents.abs();
    format!("{}{}.{:02}", sign, abs / 100, abs % 100)
}

fn main() {
    let bytes = std::fs::read("lines.csv").expect("cannot read lines.csv");
    let text = String::from_utf8_lossy(&bytes);
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);

    let mut vendors: HashMap<&str, (u64, i128)> = HashMap::new();
    let mut count = 0u64;
    let mut total = 0i128;

    // Blank lines may come before the header too.
    for line in text.lines().filter(|l| !l.trim().is_empty()).skip(1) {
        let f: Vec<&str> = line.split(',').map(str::trim).collect();
        if f.len() < 6 || f[5] != "open" {
            continue;
        }
        let qty: i128 = f[3].parse().expect("bad qty");
        let value = qty * parse_price(f[4]);
        let entry = vendors.entry(f[2]).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += value;
        count += 1;
        total += value;
    }

    let mut rows: Vec<(&str, u64, i128)> =
        vendors.into_iter().map(|(v, (n, t))| (v, n, t)).collect();
    rows.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(b.0)));

    let mut out = String::new();
    for (v, n, t) in rows {
        out.push_str(&format!("{},{},{}\n", v, n, money(t)));
    }
    out.push_str(&format!("TOTAL,{},{}\n", count, money(total)));
    std::io::stdout()
        .write_all(out.as_bytes())
        .expect("cannot write output");
}
