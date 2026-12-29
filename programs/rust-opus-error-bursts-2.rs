use std::collections::BTreeMap;
use std::io::Write;

/// Days since a fixed epoch for a Gregorian date.
fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy
}

fn seconds(stamp: &str) -> Option<i64> {
    let mut n = Vec::with_capacity(6);
    for part in stamp.split(|c| c == '-' || c == 'T' || c == ':') {
        n.push(part.parse::<i64>().ok()?);
    }
    if n.len() != 6 {
        return None;
    }
    Some(days(n[0], n[1], n[2]) * 86400 + n[3] * 3600 + n[4] * 60 + n[5])
}

fn main() {
    let bytes = std::fs::read("service.log").expect("cannot read service.log");
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim_start_matches('\u{feff}');

    let mut services: BTreeMap<&str, Vec<(i64, &str)>> = BTreeMap::new();
    for line in text.lines() {
        let mut fields = line.split_whitespace();
        if let (Some(stamp), Some("ERROR"), Some(service)) =
            (fields.next(), fields.next(), fields.next())
        {
            if let Some(t) = seconds(stamp) {
                services.entry(service).or_default().push((t, stamp));
            }
        }
    }

    let mut rows: Vec<(usize, &str, &str)> = Vec::new();
    for (service, mut entries) in services {
        entries.sort();
        let mut best = 0;
        let mut start = "";
        let mut end = 0;
        for i in 0..entries.len() {
            while end < entries.len() && entries[end].0 - entries[i].0 < 60 {
                end += 1;
            }
            if end - i > best {
                best = end - i;
                start = entries[i].1;
            }
        }
        if best >= 3 {
            rows.push((best, service, start));
        }
    }
    rows.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));

    let mut out = String::new();
    for (count, service, start) in &rows {
        out.push_str(&format!("{} {} {}\n", service, count, start));
    }
    if rows.is_empty() {
        out.push_str("no bursts\n");
    }
    std::io::stdout()
        .write_all(out.as_bytes())
        .expect("cannot write output");
}
