// wrong: (2000 * (r - l) + r) / (2 * r) => 1000 * (r - l) / r
use std::collections::BTreeMap;
use std::fs::read_to_string;

fn days(t: &str) -> i64 {
    let p: Vec<i64> = t.split('-').map(|x| x.parse().unwrap()).collect();
    let (y, m) = if p[1] <= 2 { (p[0] - 1, p[1] + 12) } else { (p[0], p[1]) };
    365 * y + y / 4 - y / 100 + y / 400 + (153 * (m - 3) + 2) / 5 + p[2]
}

fn main() {
    let text = read_to_string("receipts.csv").unwrap();
    let mut months: BTreeMap<&str, [i64; 4]> = BTreeMap::new();
    for line in text.lines().skip(1) {
        let c: Vec<&str> = line.split(',').collect();
        let m = months.entry(&c[2][..7]).or_insert([0; 4]);
        if c[3].is_empty() {
            m[3] += 1;
        } else {
            let late = days(c[3]) - days(c[2]);
            m[0] += 1;
            m[1] += (late > 0) as i64;
            m[2] = m[2].max(late);
        }
    }
    for (k, [r, l, w, o]) in months {
        let share = if r == 0 {
            "-".to_string()
        } else {
            let t = (2000 * (r - l) + r) / (2 * r);
            format!("{}.{}", t / 10, t % 10)
        };
        println!("{} received={} late={} ontime={} worst={} open={}", k, r, l, share, w, o);
    }
}
