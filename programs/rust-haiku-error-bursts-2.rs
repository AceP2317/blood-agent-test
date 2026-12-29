use std::collections::HashMap;
use std::fs;

// Days since 1970-01-01 for a proleptic Gregorian date (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

// Parse "YYYY-MM-DDTHH:MM:SS" into seconds since the epoch.
fn parse_time(ts: &str) -> Option<i64> {
    let parts: Vec<i64> = ts
        .split(|c: char| c == '-' || c == 'T' || c == ':')
        .map(|p| p.trim().parse::<i64>().ok())
        .collect::<Option<Vec<i64>>>()?;
    if parts.len() != 6 {
        return None;
    }
    let days = days_from_civil(parts[0], parts[1], parts[2]);
    Some(days * 86400 + parts[3] * 3600 + parts[4] * 60 + parts[5])
}

fn main() {
    let content = fs::read_to_string("service.log").unwrap_or_default();

    // service -> list of (seconds, original timestamp text)
    let mut groups: HashMap<String, Vec<(i64, String)>> = HashMap::new();

    for line in content.lines() {
        let mut it = line.split_whitespace();
        let (ts, level, service) = match (it.next(), it.next(), it.next()) {
            (Some(a), Some(b), Some(c)) => (a, b, c),
            _ => continue,
        };
        if level != "ERROR" {
            continue;
        }
        if let Some(secs) = parse_time(ts) {
            groups
                .entry(service.to_string())
                .or_insert_with(Vec::new)
                .push((secs, ts.to_string()));
        }
    }

    // (count, service, start)
    let mut results: Vec<(usize, String, String)> = Vec::new();

    for (service, mut entries) in groups {
        entries.sort();
        let n = entries.len();
        let mut best = 0usize;
        let mut best_start = String::new();
        let mut j = 0usize;
        for i in 0..n {
            if j < i {
                j = i;
            }
            let t0 = entries[i].0;
            while j < n && entries[j].0 - t0 < 60 {
                j += 1;
            }
            let count = j - i;
            if count > best {
                best = count;
                best_start = entries[i].1.clone();
            }
        }
        if best >= 3 {
            results.push((best, service, best_start));
        }
    }

    if results.is_empty() {
        println!("no bursts");
        return;
    }

    results.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));

    for (count, service, start) in results {
        println!("{} {} {}", service, count, start);
    }
}
