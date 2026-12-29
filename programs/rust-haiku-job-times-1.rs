use std::collections::{BTreeMap, HashMap};
use std::fs;

#[derive(Default)]
struct Stats {
    finished: u64,
    failed: u64,
    longest: Option<i64>,
    unfinished: u64,
}

/// Days from 1970-01-01 to the given proleptic Gregorian date.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// Turns `YYYY-MM-DD` and `HH:MM:SS` into seconds since the epoch.
fn parse_time(date: &str, time: &str) -> Option<i64> {
    let mut dp = date.split('-');
    let y: i64 = dp.next()?.parse().ok()?;
    let m: i64 = dp.next()?.parse().ok()?;
    let d: i64 = dp.next()?.parse().ok()?;
    if dp.next().is_some() {
        return None;
    }
    let mut tp = time.split(':');
    let h: i64 = tp.next()?.parse().ok()?;
    let mi: i64 = tp.next()?.parse().ok()?;
    let s: i64 = tp.next()?.parse().ok()?;
    if tp.next().is_some() {
        return None;
    }
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some(days_from_civil(y, m, d) * 86400 + h * 3600 + mi * 60 + s)
}

fn main() {
    let bytes = match fs::read("jobs.log") {
        Ok(b) => b,
        Err(_) => {
            println!("stray ends: 0");
            return;
        }
    };
    let text = String::from_utf8_lossy(&bytes);

    let mut stats: BTreeMap<String, Stats> = BTreeMap::new();
    // run id -> (job name, start time) for runs still going
    let mut running: HashMap<String, (String, i64)> = HashMap::new();
    let mut stray: u64 = 0;

    for line in text.lines() {
        let toks: Vec<&str> = line.split_whitespace().collect();
        if toks.len() < 3 {
            continue;
        }
        let t = match parse_time(toks[0], toks[1]) {
            Some(t) => t,
            None => continue,
        };
        let rest = &toks[2..];

        if rest[0] == "START" && rest.len() >= 3 && rest[2].starts_with("id=") {
            let name = rest[1].to_string();
            let id = rest[2][3..].to_string();
            stats.entry(name.clone()).or_default();
            // If the number is already in use, that earlier run never finished.
            if let Some((old_name, _)) = running.insert(id, (name, t)) {
                stats.entry(old_name).or_default().unfinished += 1;
            }
        } else if rest[0] == "END"
            && rest.len() >= 3
            && rest[1].starts_with("id=")
            && rest[2].starts_with("status=")
        {
            let id = &rest[1][3..];
            let status = &rest[2][7..];
            match running.remove(id) {
                Some((name, start)) => {
                    let st = stats.entry(name).or_default();
                    st.finished += 1;
                    if status == "fail" {
                        st.failed += 1;
                    }
                    let dur = t - start;
                    st.longest = Some(match st.longest {
                        Some(l) => l.max(dur),
                        None => dur,
                    });
                }
                None => stray += 1,
            }
        }
    }

    // Runs still going when the log ends never finished.
    for (_, (name, _)) in running {
        stats.entry(name).or_default().unfinished += 1;
    }

    for (name, st) in &stats {
        let longest = match st.longest {
            Some(l) => l.to_string(),
            None => "-".to_string(),
        };
        println!(
            "{} finished={} failed={} longest={} unfinished={}",
            name, st.finished, st.failed, longest, st.unfinished
        );
    }
    println!("stray ends: {}", stray);
}
