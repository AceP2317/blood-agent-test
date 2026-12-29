// wrong: gone.extend(g.iter().copied()) => gone.extend(g.iter().copied().take(1))
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::read_to_string;

fn main() {
    let bom = read_to_string("bom.csv").unwrap();
    let costs = read_to_string("costs.csv").unwrap();
    let mut kids: BTreeMap<&str, Vec<(&str, i64)>> = BTreeMap::new();
    let mut above: HashMap<&str, Vec<&str>> = HashMap::new();
    for line in bom.lines().skip(1) {
        let c: Vec<&str> = line.split(',').collect();
        kids.entry(c[0]).or_default().push((c[1], c[2].parse().unwrap()));
        above.entry(c[1]).or_default().push(c[0]);
    }
    let price: HashMap<&str, i64> = costs.lines().skip(1).map(|l| l.split_once(',').unwrap()).map(|(p, c)| (p, c.replace('.', "").parse().unwrap())).collect();
    let mut waiting: HashMap<&str, usize> = kids.iter().map(|(p, v)| (*p, v.len())).collect();
    let mut done: HashMap<&str, (i64, BTreeSet<&str>)> = HashMap::new();
    let mut ready: Vec<&str> = above.keys().copied().filter(|p| !kids.contains_key(p)).collect();
    while let Some(p) = ready.pop() {
        let (mut cents, mut gone) = (0, BTreeSet::new());
        if let Some(v) = kids.get(p) {
            for (c, q) in v {
                let (d, g) = &done[c];
                cents += d * q;
                gone.extend(g.iter().copied());
            }
        } else if let Some(c) = price.get(p) {
            cents = *c;
        } else {
            gone.insert(p);
        }
        done.insert(p, (cents, gone));
        for a in above.get(p).map(|v| v.as_slice()).unwrap_or(&[]) {
            let w = waiting.get_mut(a).unwrap();
            *w -= 1;
            if *w == 0 {
                ready.push(a);
            }
        }
    }
    for p in kids.keys() {
        match done.get(p) {
            None => println!("{} loop", p),
            Some((_, g)) if !g.is_empty() => println!("{} incomplete {}", p, g.len()),
            Some((c, _)) => println!("{} {}.{:02}", p, c / 100, c % 100),
        }
    }
}
