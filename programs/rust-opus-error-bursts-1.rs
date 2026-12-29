use std::collections::BTreeMap;
use std::io::Write;

/// Seconds since 1970-01-01 for `YYYY-MM-DDTHH:MM:SS`.
fn parse_time(s: &str) -> Option<i64> {
    let (date, time) = s.split_once('T')?;
    let d: Vec<i64> = date.split('-').map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let t: Vec<i64> = time.split(':').map(|x| x.parse().ok()).collect::<Option<_>>()?;
    if d.len() != 3 || t.len() != 3 {
        return None;
    }
    // Count years from March, so that the leap day falls at the end.
    let y = if d[1] <= 2 { d[0] - 1 } else { d[0] };
    let m = (d[1] + 9) % 12;
    let days = 365 * y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400)
        + (153 * m + 2) / 5
        + d[2]
        - 1
        - 719_468;
    Some(days * 86_400 + t[0] * 3_600 + t[1] * 60 + t[2])
}

fn main() {
    let bytes = std::fs::read("service.log").expect("cannot read service.log");
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim_start_matches('\u{feff}');

    let mut services: BTreeMap<&str, Vec<(i64, &str)>> = BTreeMap::new();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        if let (Some(stamp), Some("ERROR"), Some(service)) =
            (parts.next(), parts.next(), parts.next())
        {
            if let Some(t) = parse_time(stamp) {
                services.entry(service).or_default().push((t, stamp));
            }
        }
    }

    let mut results: Vec<(usize, &str, &str)> = Vec::new();
    for (service, mut entries) in services {
        entries.sort_unstable();
        let mut best = 0;
        let mut start = "";
        let mut end = 0;
        for (i, &(t, stamp)) in entries.iter().enumerate() {
            while end < entries.len() && entries[end].0 - t < 60 {
                end += 1;
            }
            if end - i > best {
                best = end - i;
                start = stamp;
            }
        }
        if best >= 3 {
            results.push((best, service, start));
        }
    }
    results.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));

    let mut out = String::new();
    if results.is_empty() {
        out.push_str("no bursts\n");
    }
    for (count, service, start) in results {
        out.push_str(&format!("{} {} {}\n", service, count, start));
    }
    std::io::stdout().write_all(out.as_bytes()).expect("cannot write output");
}
