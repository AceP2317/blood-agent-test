use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::Write as _;

fn read(name: &str) -> String {
    let bytes = std::fs::read(name).unwrap_or_else(|e| panic!("cannot read {}: {}", name, e));
    String::from_utf8(bytes).unwrap_or_else(|e| panic!("{} is not UTF-8: {}", name, e))
}

/// Parses a decimal amount into cents.
fn parse_cents(s: &str) -> Option<i128> {
    let s = s.trim();
    let (neg, digits) = match s.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, s),
    };
    let (whole, frac) = digits.split_once('.')?;
    if frac.len() != 2 {
        return None;
    }
    let cents = whole.parse::<i128>().ok()? * 100 + frac.parse::<i128>().ok()?;
    Some(if neg { -cents } else { cents })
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
    for line in bom.lines().skip(1) {
        if line.trim().is_empty() {
            continue;
        }
        let mut f = line.split(',');
        let parent = f.next().unwrap();
        let child = f.next().expect("bom row without a child");
        let qty: i128 = f.next().expect("bom row without a qty").trim().parse().expect("bad qty");
        let p = intern(&mut ids, &mut names, parent);
        let c = intern(&mut ids, &mut names, child);
        edges.push((p, c, qty));
    }

    let n = names.len();
    // A repeated pair simply stays as two edges; the quantities add up in the sum.
    let mut children: Vec<Vec<(usize, i128)>> = vec![Vec::new(); n];
    let mut parents: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(p, c, q) in &edges {
        children[p].push((c, q));
        parents[c].push(p);
    }

    let mut cost: Vec<Option<i128>> = vec![None; n];
    for line in costs.lines().skip(1) {
        if let Some((part, value)) = line.split_once(',') {
            if let Some(&id) = ids.get(part) {
                if children[id].is_empty() {
                    cost[id] = parse_cents(value);
                }
            }
        }
    }

    // Children-first order. A part never reached has a loop somewhere in its tree.
    let mut waiting: Vec<usize> = children.iter().map(|c| c.len()).collect();
    let mut order: Vec<usize> = (0..n).filter(|&i| waiting[i] == 0).collect();
    let missing: Vec<usize> = order.iter().copied().filter(|&i| cost[i].is_none()).collect();
    let mut resolved = vec![false; n];
    let mut next = 0;
    while next < order.len() {
        let part = order[next];
        next += 1;
        resolved[part] = true;
        for &p in &parents[part] {
            waiting[p] -= 1;
            if waiting[p] == 0 {
                order.push(p);
            }
        }
    }
    let made: Vec<usize> = order.iter().copied().filter(|&i| !children[i].is_empty()).collect();

    // Count distinct missing parts, 64 of them per pass over the tree.
    let mut missing_count = vec![0u64; n];
    let mut mask = vec![0u64; n];
    for chunk in missing.chunks(64) {
        mask.iter_mut().for_each(|m| *m = 0);
        for (bit, &part) in chunk.iter().enumerate() {
            mask[part] = 1 << bit;
        }
        for &part in &made {
            let m = children[part].iter().fold(0, |acc, &(c, _)| acc | mask[c]);
            mask[part] = m;
            missing_count[part] += u64::from(m.count_ones());
        }
    }

    for &part in &made {
        if missing_count[part] == 0 {
            let total = children[part]
                .iter()
                .map(|&(c, q)| q * cost[c].expect("child cost is known"))
                .sum();
            cost[part] = Some(total);
        }
    }

    let mut listed: Vec<usize> = (0..n).filter(|&i| !children[i].is_empty()).collect();
    listed.sort_unstable_by_key(|&i| names[i]);
    let mut out = String::new();
    for i in listed {
        if !resolved[i] {
            writeln!(out, "{} loop", names[i]).unwrap();
        } else if let Some(c) = cost[i] {
            let sign = if c < 0 { "-" } else { "" };
            let a = c.abs();
            writeln!(out, "{} {}{}.{:02}", names[i], sign, a / 100, a % 100).unwrap();
        } else {
            writeln!(out, "{} incomplete {}", names[i], missing_count[i]).unwrap();
        }
    }
    std::io::stdout().write_all(out.as_bytes()).unwrap();
}
