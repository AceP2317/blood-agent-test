use std::collections::{BTreeMap, HashMap};
use std::fs;

struct Stats {
    finished: u64,
    failed: u64,
    longest: Option<i64>,
    unfinished: u64,
}

impl Stats {
    fn new() -> Self {
        Stats {
            finished: 0,
            failed: 0,
            longest: None,
            unfinished: 0,
        }
    }
}

// Days since 1970-01-01 for a proleptic Gregorian date.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn parse_ts(date: &str, time: &str) -> Option<i64> {
    let mut dp = date.split('-');
    let y: i64 = dp.next()?.parse().ok()?;
    let m: i64 = dp.next()?.parse().ok()?;
    let d: i64 = dp.next()?.parse().ok()?;
    let mut tp = time.split(':');
    let hh: i64 = tp.next()?.parse().ok()?;
    let mm: i64 = tp.next()?.parse().ok()?;
    let ss: i64 = tp.next()?.parse().ok()?;
    Some(days_from_civil(y, m, d) * 86400 + hh * 3600 + mm * 60 + ss)
}

fn parse_id(s: &str) -> Option<u64> {
    s.strip_prefix("id=")?.parse().ok()
}

fn main() {
    let bytes = fs::read("jobs.log").unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);

    // run number -> (job name, start time in seconds)
    let mut open: HashMap<u64, (String, i64)> = HashMap::new();
    let mut stats: BTreeMap<String, Stats> = BTreeMap::new();
    let mut stray: u64 = 0;

    for line in text.lines() {
        let toks: Vec<&str> = line.split_whitespace().collect();
        if toks.len() < 5 {
            continue;
        }
        let ts = match parse_ts(toks[0], toks[1]) {
            Some(t) => t,
            None => continue,
        };
        match toks[2] {
            "START" => {
                let id = match parse_id(toks[4]) {
                    Some(v) => v,
                    None => continue,
                };
                let name = toks[3].to_string();
                stats.entry(name.clone()).or_insert_with(Stats::new);
                if let Some((old_name, _)) = open.insert(id, (name, ts)) {
                    // The earlier run under this number never finished.
                    stats.get_mut(&old_name).unwrap().unfinished += 1;
                }
            }
            "END" => {
                let id = match parse_id(toks[3]) {
                    Some(v) => v,
                    None => continue,
                };
                let status = match toks[4].strip_prefix("status=") {
                    Some(s) => s,
                    None => continue,
                };
                match open.remove(&id) {
                    Some((name, start)) => {
                        let st = stats.get_mut(&name).unwrap();
                        st.finished += 1;
                        if status == "fail" {
                            st.failed += 1;
                        }
                        let dur = ts - start;
                        st.longest = Some(match st.longest {
                            Some(l) => l.max(dur),
                            None => dur,
                        });
                    }
                    None => stray += 1,
                }
            }
            _ => {}
        }
    }

    // Runs still going when the log ended never finished.
    for (_, (name, _)) in open {
        stats.get_mut(&name).unwrap().unfinished += 1;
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
