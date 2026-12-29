use std::collections::{BTreeMap, HashMap};
use std::io::Write;

#[derive(Default)]
struct Job {
    finished: u64,
    failed: u64,
    longest: Option<i64>,
    unfinished: u64,
}

/// Days since 1970-01-01 in the Gregorian calendar.
fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

fn seconds(date: &str, time: &str) -> Option<i64> {
    let d: Vec<i64> = date.split('-').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    let t: Vec<i64> = time.split(':').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    if d.len() != 3 || t.len() != 3 {
        return None;
    }
    Some(days(d[0], d[1], d[2]) * 86400 + t[0] * 3600 + t[1] * 60 + t[2])
}

fn main() {
    let bytes = std::fs::read("jobs.log").expect("cannot read jobs.log");
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim_start_matches('\u{feff}');

    let mut jobs: BTreeMap<&str, Job> = BTreeMap::new();
    let mut going: HashMap<&str, (&str, i64)> = HashMap::new();
    let mut stray = 0u64;

    for line in text.lines() {
        let words: Vec<&str> = line.trim_end().split(' ').collect();
        if words.len() < 4 {
            continue;
        }
        let now = match seconds(words[0], words[1]) {
            Some(s) => s,
            None => continue,
        };
        match words[2] {
            "START" => {
                let id = match words.get(4).and_then(|w| w.strip_prefix("id=")) {
                    Some(id) => id,
                    None => continue,
                };
                let name = words[3];
                jobs.entry(name).or_default();
                if let Some((old, _)) = going.insert(id, (name, now)) {
                    jobs.entry(old).or_default().unfinished += 1;
                }
            }
            "END" => {
                let id = match words[3].strip_prefix("id=") {
                    Some(id) => id,
                    None => continue,
                };
                match going.remove(id) {
                    Some((name, begun)) => {
                        let job = jobs.entry(name).or_default();
                        job.finished += 1;
                        if words.get(4) == Some(&"status=fail") {
                            job.failed += 1;
                        }
                        job.longest = job.longest.max(Some(now - begun));
                    }
                    None => stray += 1,
                }
            }
            _ => {}
        }
    }
    for (name, _) in going.values() {
        jobs.entry(name).or_default().unfinished += 1;
    }

    let mut out = String::new();
    for (name, j) in &jobs {
        let longest = j.longest.map_or("-".to_string(), |s| s.to_string());
        out.push_str(&format!(
            "{} finished={} failed={} longest={} unfinished={}\n",
            name, j.finished, j.failed, longest, j.unfinished
        ));
    }
    out.push_str(&format!("stray ends: {}\n", stray));
    std::io::stdout().write_all(out.as_bytes()).expect("cannot write output");
}
