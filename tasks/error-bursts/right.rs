// wrong: >= 60 => > 60
use std::collections::BTreeMap;
use std::fs::read_to_string;

fn seconds(t: &str) -> i64 {
    let n = |a: usize, b: usize| t[a..b].parse::<i64>().unwrap();
    let (y, m) = if n(5, 7) <= 2 { (n(0, 4) - 1, n(5, 7) + 12) } else { (n(0, 4), n(5, 7)) };
    let days = 365 * y + y / 4 - y / 100 + y / 400 + (153 * (m - 3) + 2) / 5 + n(8, 10);
    days * 86400 + n(11, 13) * 3600 + n(14, 16) * 60 + n(17, 19)
}

fn main() {
    let text = read_to_string("service.log").unwrap();
    let mut by: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for line in text.lines() {
        let w: Vec<&str> = line.splitn(4, ' ').collect();
        if w[1] == "ERROR" {
            by.entry(w[2]).or_default().push(w[0]);
        }
    }
    let mut found: Vec<(usize, &str, &str)> = Vec::new();
    for (service, mut times) in by {
        times.sort();
        let (mut best, mut start, mut i) = (0, "", 0);
        for j in 0..times.len() {
            while seconds(times[j]) - seconds(times[i]) >= 60 {
                i += 1;
            }
            if j - i + 1 > best {
                best = j - i + 1;
                start = times[i];
            }
        }
        if best >= 3 {
            found.push((best, service, start));
        }
    }
    found.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
    for (n, s, t) in &found {
        println!("{} {} {}", s, n, t);
    }
    if found.is_empty() {
        println!("no bursts");
    }
}
