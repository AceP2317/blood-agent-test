use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;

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
    let parse = |s: &str, sep: char| -> Option<Vec<i64>> {
        let v: Option<Vec<i64>> = s.split(sep).map(|p| p.parse().ok()).collect();
        v.filter(|v| v.len() == 3)
    };
    let d = parse(date, '-')?;
    let t = parse(time, ':')?;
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
            Some(t) => t,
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
                    Some((name, start)) => {
                        let job = jobs.entry(name).or_default();
                        job.finished += 1;
                        if words.get(4) == Some(&"status=fail") {
                            job.failed += 1;
                        }
                        let len = now - start;
                        job.longest = Some(job.longest.map_or(len, |l| l.max(len)));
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
        let longest = j.longest.map_or("-".to_string(), |l| l.to_string());
        writeln!(
            out,
            "{} finished={} failed={} longest={} unfinished={}",
            name, j.finished, j.failed, longest, j.unfinished
        )
        .unwrap();
    }
    writeln!(out, "stray ends: {}", stray).unwrap();
    print!("{}", out);
}
