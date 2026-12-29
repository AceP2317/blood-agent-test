use std::collections::HashMap;
use std::io::Write;

fn read(name: &str) -> String {
    let bytes = std::fs::read(name).unwrap_or_else(|e| panic!("cannot read {}: {}", name, e));
    String::from_utf8(bytes).unwrap_or_else(|e| panic!("{} is not UTF-8: {}", name, e))
}

fn intern<'a>(ids: &mut HashMap<&'a str, usize>, names: &mut Vec<&'a str>, s: &'a str) -> usize {
    *ids.entry(s).or_insert_with(|| {
        names.push(s);
        names.len() - 1
    })
}

fn main() {
    let bom = read("bom.csv");
    let costs = read("costs.csv");

    let mut ids: HashMap<&str, usize> = HashMap::new();
    let mut names: Vec<&str> = Vec::new();
    let mut edges: Vec<(usize, usize, i128)> = Vec::new();
    for line in bom.lines().skip(1).filter(|l| !l.trim().is_empty()) {
        let mut f = line.split(',');
        let parent = intern(&mut ids, &mut names, f.next().unwrap());
        let child = intern(&mut ids, &mut names, f.next().expect("missing child"));
        let qty = f.next().expect("missing qty").trim().parse().expect("bad qty");
        edges.push((parent, child, qty));
    }

    let n = names.len();
    // Repeated pairs may stay as separate edges: the sums come out the same.
    let mut children: Vec<Vec<(usize, i128)>> = vec![Vec::new(); n];
    let mut parents: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(p, c, q) in &edges {
        children[p].push((c, q));
        parents[c].push(p);
    }

    let mut cost: Vec<Option<i128>> = vec![None; n];
    for line in costs.lines().skip(1).filter(|l| !l.trim().is_empty()) {
        let (part, value) = line.split_once(',').expect("missing cost");
        if let Some(&id) = ids.get(part) {
            if children[id].is_empty() {
                let cents = value.trim().replace('.', "").parse().expect("bad cost");
                cost[id] = Some(cents);
            }
        }
    }

    // Each purchased part with no cost gets one bit.
    let mut bit: Vec<Option<usize>> = vec![None; n];
    let mut missing = 0;
    for i in 0..n {
        if children[i].is_empty() && cost[i].is_none() {
            bit[i] = Some(missing);
            missing += 1;
        }
    }
    let words = (missing + 63) / 64;

    // Work upwards from purchased parts. A part that is never reached
    // has a loop somewhere in its tree.
    let mut waiting: Vec<usize> = children.iter().map(|c| c.len()).collect();
    let mut ready: Vec<usize> = (0..n).filter(|&i| waiting[i] == 0).collect();
    let mut done = vec![false; n];
    // Missing parts below each made part; empty when there are none.
    let mut sets: Vec<Vec<u64>> = vec![Vec::new(); n];
    while let Some(i) = ready.pop() {
        done[i] = true;
        if !children[i].is_empty() {
            let mut set: Vec<u64> = Vec::new();
            for &(c, _) in &children[i] {
                if cost[c].is_some() {
                    continue;
                }
                if set.is_empty() {
                    set = vec![0; words];
                }
                if let Some(b) = bit[c] {
                    set[b / 64] |= 1 << (b % 64);
                } else {
                    for (a, b) in set.iter_mut().zip(&sets[c]) {
                        *a |= *b;
                    }
                }
            }
            if set.is_empty() {
                cost[i] = Some(children[i].iter().map(|&(c, q)| q * cost[c].unwrap()).sum());
            }
            sets[i] = set;
        }
        for &p in &parents[i] {
            waiting[p] -= 1;
            if waiting[p] == 0 {
                ready.push(p);
            }
        }
    }

    let mut made: Vec<usize> = (0..n).filter(|&i| !children[i].is_empty()).collect();
    made.sort_by_key(|&i| names[i]);
    let mut out = String::new();
    for i in made {
        let result = if !done[i] {
            "loop".to_string()
        } else if let Some(c) = cost[i] {
            let sign = if c < 0 { "-" } else { "" };
            let a = c.abs();
            format!("{}{}.{:02}", sign, a / 100, a % 100)
        } else {
            let count: u32 = sets[i].iter().map(|w| w.count_ones()).sum();
            format!("incomplete {}", count)
        };
        out.push_str(names[i]);
        out.push(' ');
        out.push_str(&result);
        out.push('\n');
    }
    std::io::stdout().write_all(out.as_bytes()).expect("cannot write output");
}
