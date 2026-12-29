use std::collections::BTreeMap;
use std::fs;

#[derive(Default)]
struct Stats {
    received: i64,
    late: i64,
    open: i64,
    worst: i64,
}

// Parses YYYY-MM-DD into (year, month, day).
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

// Day number of a civil date (proleptic Gregorian); differences give calendar days.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn main() {
    let text = fs::read_to_string("receipts.csv").unwrap_or_default();
    let text = text.trim_start_matches('\u{feff}');

    let mut months: BTreeMap<(i64, i64), Stats> = BTreeMap::new();

    for line in text.lines() {
        let f: Vec<&str> = line.split(',').map(|x| x.trim()).collect();
        if f.len() < 3 {
            continue;
        }
        // Skips the header, and any line whose promised date is not a date.
        let promised = match parse_date(f[2]) {
            Some(p) => p,
            None => continue,
        };
        let recv_str = if f.len() > 3 { f[3] } else { "" };

        let received = if recv_str.is_empty() {
            None
        } else {
            match parse_date(recv_str) {
                Some(r) => Some(r),
                None => continue,
            }
        };

        let st = months.entry((promised.0, promised.1)).or_default();
        match received {
            None => st.open += 1,
            Some(r) => {
                st.received += 1;
                let diff = days_from_civil(r.0, r.1, r.2)
                    - days_from_civil(promised.0, promised.1, promised.2);
                if diff > 0 {
                    st.late += 1;
                    if diff > st.worst {
                        st.worst = diff;
                    }
                }
            }
        }
    }

    let mut out = String::new();
    for ((y, m), st) in &months {
        let p = if st.received == 0 {
            "-".to_string()
        } else {
            let ontime = st.received - st.late;
            // Percent in tenths, rounded half up: floor(1000*ontime/R + 0.5).
            let tenths = (2000 * ontime + st.received) / (2 * st.received);
            format!("{}.{}", tenths / 10, tenths % 10)
        };
        out.push_str(&format!(
            "{:04}-{:02} received={} late={} ontime={} worst={} open={}\n",
            y, m, st.received, st.late, p, st.worst, st.open
        ));
    }
    print!("{}", out);
}
