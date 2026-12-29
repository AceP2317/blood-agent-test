use std::collections::BTreeMap;
use std::fs;
use std::process;

#[derive(Default)]
struct Stat {
    received: i64,
    late: i64,
    open: i64,
    worst: i64,
}

/// Parses YYYY-MM-DD into (year, month, day).
fn parse_date(s: &str) -> Option<(i64, i64, i64)> {
    let mut it = s.trim().split('-');
    let y: i64 = it.next()?.trim().parse().ok()?;
    let m: i64 = it.next()?.trim().parse().ok()?;
    let d: i64 = it.next()?.trim().parse().ok()?;
    if it.next().is_some() {
        return None;
    }
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some((y, m, d))
}

/// Days since a fixed epoch for a civil date (proleptic Gregorian).
/// Based on Howard Hinnant's days_from_civil algorithm.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn main() {
    let bytes = match fs::read("receipts.csv") {
        Ok(b) => b,
        Err(e) => {
            eprintln!("cannot read receipts.csv: {}", e);
            process::exit(1);
        }
    };
    let text = String::from_utf8_lossy(&bytes);

    let mut stats: BTreeMap<(i64, i64), Stat> = BTreeMap::new();

    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split(',').collect();
        let promised = match fields.get(2).and_then(|s| parse_date(s)) {
            Some(p) => p,
            None => continue, // header or malformed line
        };
        let st = stats.entry((promised.0, promised.1)).or_default();

        let received_str = fields.get(3).map(|s| s.trim()).unwrap_or("");
        if received_str.is_empty() {
            st.open += 1;
            continue;
        }
        let received = match parse_date(received_str) {
            Some(r) => r,
            None => {
                st.open += 1;
                continue;
            }
        };

        st.received += 1;
        let diff = days_from_civil(received.0, received.1, received.2)
            - days_from_civil(promised.0, promised.1, promised.2);
        if diff > 0 {
            st.late += 1;
            if diff > st.worst {
                st.worst = diff;
            }
        }
    }

    let mut out = String::new();
    for ((y, m), st) in &stats {
        let ontime_pct = if st.received == 0 {
            "-".to_string()
        } else {
            let ontime = st.received - st.late;
            // Percent in tenths, rounded half up: floor((2*a + b) / (2*b)) with a = ontime*1000, b = received.
            let tenths = (2 * ontime * 1000 + st.received) / (2 * st.received);
            format!("{}.{}", tenths / 10, tenths % 10)
        };
        out.push_str(&format!(
            "{:04}-{:02} received={} late={} ontime={} worst={} open={}\n",
            y, m, st.received, st.late, ontime_pct, st.worst, st.open
        ));
    }
    print!("{}", out);
}
