use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;

#[derive(Default)]
struct Month {
    received: u64,
    late: u64,
    worst: i64,
    open: u64,
}

/// Parses YYYY-MM-DD.
fn parse_date(s: &str) -> Option<(i64, i64, i64)> {
    let mut parts = s.split('-');
    let y = parts.next()?.parse().ok()?;
    let m = parts.next()?.parse().ok()?;
    let d = parts.next()?.parse().ok()?;
    Some((y, m, d))
}

/// Days since a fixed epoch in the proleptic Gregorian calendar.
fn day_number((y, m, d): (i64, i64, i64)) -> i64 {
    // Count years from March so the leap day is the last day of the year.
    let y = if m <= 2 { y - 1 } else { y };
    let shifted = (m + 9) % 12;
    365 * y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + (153 * shifted + 2) / 5 + d
}

fn clean(s: &str) -> &str {
    s.trim().trim_matches('"').trim()
}

fn main() {
    let bytes = std::fs::read("receipts.csv").expect("cannot read receipts.csv");
    let text = String::from_utf8_lossy(&bytes);
    let mut months: BTreeMap<(i64, i64), Month> = BTreeMap::new();

    for line in text.lines().skip(1) {
        // The dates are the last two fields, so commas in a vendor do no harm.
        let mut fields = line.rsplitn(3, ',');
        let received = clean(fields.next().unwrap_or(""));
        let promised = match parse_date(clean(fields.next().unwrap_or(""))) {
            Some(p) => p,
            None => continue,
        };
        let month = months.entry((promised.0, promised.1)).or_default();
        match parse_date(received) {
            None => month.open += 1,
            Some(r) => {
                month.received += 1;
                let days = day_number(r) - day_number(promised);
                if days > 0 {
                    month.late += 1;
                    month.worst = month.worst.max(days);
                }
            }
        }
    }

    let mut out = String::new();
    for ((y, m), s) in &months {
        let ontime = if s.received == 0 {
            "-".to_string()
        } else {
            // Tenths of a percent, half rounded up, in integers.
            let tenths = (2000 * (s.received - s.late) + s.received) / (2 * s.received);
            format!("{}.{}", tenths / 10, tenths % 10)
        };
        writeln!(
            out,
            "{:04}-{:02} received={} late={} ontime={} worst={} open={}",
            y, m, s.received, s.late, ontime, s.worst, s.open
        )
        .unwrap();
    }
    std::io::stdout().write_all(out.as_bytes()).unwrap();
}
