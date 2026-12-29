// wrong: jobs.get_mut(old.0).unwrap()[3] += 1; => let _ = old;
use std::collections::{BTreeMap, HashMap};
use std::fs::read_to_string;

fn seconds(d: &str, t: &str) -> i64 {
    let p: Vec<i64> = d.split('-').map(|x| x.parse().unwrap()).collect();
    let q: Vec<i64> = t.split(':').map(|x| x.parse().unwrap()).collect();
    let (y, m) = if p[1] <= 2 { (p[0] - 1, p[1] + 12) } else { (p[0], p[1]) };
    let days = 365 * y + y / 4 - y / 100 + y / 400 + (153 * (m - 3) + 2) / 5 + p[2];
    days * 86400 + q[0] * 3600 + q[1] * 60 + q[2]
}

fn main() {
    let text = read_to_string("jobs.log").unwrap();
    let mut live: HashMap<&str, (&str, i64)> = HashMap::new();
    let mut jobs: BTreeMap<&str, [i64; 4]> = BTreeMap::new();
    let mut stray = 0;
    for line in text.lines() {
        let w: Vec<&str> = line.split(' ').collect();
        if w.len() == 5 && w[2] == "START" && w[4].starts_with("id=") {
            jobs.entry(w[3]).or_insert([0, 0, -1, 0]);
            if let Some(old) = live.insert(&w[4][3..], (w[3], seconds(w[0], w[1]))) {
                jobs.get_mut(old.0).unwrap()[3] += 1;
            }
        } else if w.len() == 5 && w[2] == "END" && w[3].starts_with("id=") {
            match live.remove(&w[3][3..]) {
                None => stray += 1,
                Some((name, began)) => {
                    let j = jobs.get_mut(name).unwrap();
                    j[0] += 1;
                    j[1] += (w[4] == "status=fail") as i64;
                    j[2] = j[2].max(seconds(w[0], w[1]) - began);
                }
            }
        }
    }
    for (name, _) in live.values() {
        jobs.get_mut(name).unwrap()[3] += 1;
    }
    for (n, [f, x, s, u]) in &jobs {
        let longest = if *f == 0 { "-".to_string() } else { s.to_string() };
        println!("{} finished={} failed={} longest={} unfinished={}", n, f, x, longest, u);
    }
    println!("stray ends: {}", stray);
}
