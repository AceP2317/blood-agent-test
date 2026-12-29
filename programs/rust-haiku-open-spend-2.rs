use std::collections::BTreeMap;
use std::io::{self, Write};

/// Parses a plain decimal such as `-12`, `7.5`, `0.0015` or `.5` into
/// (digits as an integer, number of fractional digits). Exact, no floats.
fn parse_dec(s: &str) -> Option<(i128, u32)> {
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
    if ip.is_empty() && fp.is_empty() {
        return None;
    }
    if !ip.bytes().all(|b| b.is_ascii_digit()) || !fp.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut v: i128 = 0;
    for b in ip.bytes().chain(fp.bytes()) {
        v = v.checked_mul(10)?.checked_add((b - b'0') as i128)?;
    }
    if neg {
        v = -v;
    }
    Some((v, fp.len() as u32))
}

fn pow10(k: u32) -> i128 {
    10i128.pow(k)
}

/// Rounds an exact value S / 10^d to whole cents, half up.
fn to_cents(s: i128, d: u32) -> i128 {
    let p = pow10(d);
    // floor((100*S + p/2) / p), computed without halves: floor((200*S + p) / (2p))
    (200 * s + p).div_euclid(2 * p)
}

fn money(c: i128) -> String {
    let neg = c < 0;
    let a = c.abs();
    format!("{}{}.{:02}", if neg { "-" } else { "" }, a / 100, a % 100)
}

fn main() {
    let bytes = match std::fs::read("lines.csv") {
        Ok(b) => b,
        Err(e) => {
            eprintln!("cannot read lines.csv: {}", e);
            std::process::exit(1);
        }
    };
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim_start_matches('\u{feff}');

    let mut rows = text.lines().filter(|l| !l.trim().is_empty());
    rows.next(); // header

    // Each open line as (vendor, exact product numerator, fractional digits).
    let mut open: Vec<(String, i128, u32)> = Vec::new();
    for line in rows {
        let f: Vec<&str> = line.split(',').collect();
        if f.len() < 6 {
            continue;
        }
        if f[5].trim() != "open" {
            continue;
        }
        let (q, qf) = match parse_dec(f[3]) {
            Some(x) => x,
            None => continue,
        };
        let (p, pf) = match parse_dec(f[4]) {
            Some(x) => x,
            None => continue,
        };
        open.push((f[2].trim().to_string(), q * p, qf + pf));
    }

    // Common scale for every exact value: 10^d.
    let d = open.iter().map(|r| r.2).max().unwrap_or(0);

    let mut per_vendor: BTreeMap<String, (usize, i128)> = BTreeMap::new();
    let mut total_lines: usize = 0;
    let mut total_s: i128 = 0;
    for (vendor, num, frac) in &open {
        let s = num * pow10(d - frac);
        let e = per_vendor.entry(vendor.clone()).or_insert((0, 0));
        e.0 += 1;
        e.1 += s;
        total_lines += 1;
        total_s += s;
    }

    let mut out: Vec<(String, usize, i128)> = per_vendor
        .into_iter()
        .map(|(v, (n, s))| (v, n, s))
        .collect();
    // Greatest exact total first; ties by ascending vendor.
    out.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));

    let mut buf = String::new();
    for (v, n, s) in &out {
        buf.push_str(&format!("{},{},{}\n", v, n, money(to_cents(*s, d))));
    }
    buf.push_str(&format!(
        "TOTAL,{},{}\n",
        total_lines,
        money(to_cents(total_s, d))
    ));

    let stdout = io::stdout();
    let mut lock = stdout.lock();
    let _ = lock.write_all(buf.as_bytes());
    let _ = lock.flush();
}
