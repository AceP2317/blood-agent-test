// wrong: e.1.max(level + 1) => level + 1
use std::collections::{BTreeMap, HashMap};
use std::fs::read_to_string;

fn main() {
    let bom = read_to_string("bom.csv").unwrap();
    let demand = read_to_string("demand.csv").unwrap();
    let mut children: HashMap<&str, Vec<(&str, i64)>> = HashMap::new();
    let mut waiting: HashMap<&str, usize> = HashMap::new();
    for line in bom.lines().skip(1) {
        let c: Vec<&str> = line.split(',').collect();
        children.entry(c[0]).or_default().push((c[1], c[2].parse().unwrap()));
        *waiting.entry(c[1]).or_insert(0) += 1;
        waiting.entry(c[0]).or_insert(0);
    }
    // part -> needed, level or -1 when the demand has not reached it
    let mut need: BTreeMap<&str, (i64, i64)> = waiting.keys().map(|p| (*p, (0, -1))).collect();
    for line in demand.lines().skip(1) {
        let c: Vec<&str> = line.split(',').collect();
        let e = need.entry(c[0]).or_insert((0, 0));
        e.0 += c[1].parse::<i64>().unwrap();
        e.1 = 0;
    }
    let mut ready: Vec<&str> = waiting.iter().filter(|(_, n)| **n == 0).map(|(p, _)| *p).collect();
    ready.sort();
    while let Some(p) = ready.pop() {
        let (n, level) = need[p];
        for (c, q) in children.get(p).map(|v| v.as_slice()).unwrap_or(&[]) {
            if level >= 0 {
                let e = need.get_mut(c).unwrap();
                e.0 += n * q;
                e.1 = e.1.max(level + 1);
            }
            let w = waiting.get_mut(c).unwrap();
            *w -= 1;
            if *w == 0 {
                ready.push(c);
            }
        }
    }
    for (p, (n, level)) in &need {
        if *level >= 0 && !children.contains_key(p) {
            println!("{},{},{}", p, n, level);
        }
    }
}
