use std::collections::HashMap;
use std::fs;

/// Days since 1970-01-01 for a proleptic Gregorian date.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400; // [0, 399]
    let mp = (m + 9) % 12; // March = 0
    let doy = (153 * mp + 2) / 5 + d - 1; // [0, 365]
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
    era * 146097 + doe - 719468
}

/// Converts "YYYY-MM-DDTHH:MM:SS" into seconds since the epoch.
fn parse_ts(s: &str) -> Option<i64> {
    if s.len() < 19 {
        return None;
    }
    let num = |a: usize, e: usize| -> Option<i64> { s.get(a..e)?.parse::<i64>().ok() };
    let y = num(0, 4)?;
    let mo = num(5, 7)?;
    let d = num(8, 10)?;
    let h = num(11, 13)?;
    let mi = num(14, 16)?;
    let se = num(17, 19)?;
    Some(days_from_civil(y, mo, d) * 86400 + h * 3600 + mi * 60 + se)
}

fn main() {
    let bytes = fs::read("service.log").unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);

    // service -> list of (seconds, original timestamp text)
    let mut groups: HashMap<String, Vec<(i64, String)>> = HashMap::new();

    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut it = line.split_whitespace();
        let ts = match it.next() {
            Some(t) => t,
            None => continue,
        };
        let level = match it.next() {
            Some(l) => l,
            None => continue,
        };
        if level != "ERROR" {
            continue;
        }
        let service = match it.next() {
            Some(s) => s,
            None => continue,
        };
        let secs = match parse_ts(ts) {
            Some(v) => v,
            None => continue,
        };
        groups
            .entry(service.to_string())
            .or_insert_with(Vec::new)
            .push((secs, ts.to_string()));
    }

    // (count, service, start)
    let mut results: Vec<(usize, String, String)> = Vec::new();

    for (service, mut entries) in groups {
        entries.sort();
        let n = entries.len();
        let mut best_count = 0usize;
        let mut best_start = String::new();
        let mut j = 0usize;
        for i in 0..n {
            let t0 = entries[i].0;
            if j < i {
                j = i;
            }
            while j < n && entries[j].0 - t0 < 60 {
                j += 1;
            }
            let count = j - i;
            // Strictly greater keeps the earliest start on ties.
            if count > best_count {
                best_count = count;
                best_start = entries[i].1.clone();
            }
        }
        if best_count >= 3 {
            results.push((best_count, service, best_start));
        }
    }

    if results.is_empty() {
        println!("no bursts");
        return;
    }

    results.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));

    let mut out = String::new();
    for (count, service, start) in &results {
        out.push_str(&format!("{} {} {}\n", service, count, start));
    }
    print!("{}", out);
}
