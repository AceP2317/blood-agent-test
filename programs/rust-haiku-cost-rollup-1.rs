use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};

/// Parse a money value such as "12.34" into cents.
fn parse_cents(s: &str) -> i128 {
    let neg = s.starts_with('-');
    let s = s.trim_start_matches(|c| c == '-' || c == '+');
    let (ip, fp) = match s.find('.') {
        Some(i) => (&s[..i], &s[i + 1..]),
        None => (s, ""),
    };
    let whole: i128 = if ip.is_empty() { 0 } else { ip.parse().unwrap_or(0) };
    let fb = fp.as_bytes();
    let mut frac: i128 = 0;
    for k in 0..2 {
        let d = if k < fb.len() && fb[k].is_ascii_digit() {
            (fb[k] - b'0') as i128
        } else {
            0
        };
        frac = frac * 10 + d;
    }
    let v = whole * 100 + frac;
    if neg {
        -v
    } else {
        v
    }
}

fn fmt_cents(v: i128) -> String {
    let neg = v < 0;
    let a = v.unsigned_abs();
    format!("{}{}.{:02}", if neg { "-" } else { "" }, a / 100, a % 100)
}

fn intern(map: &mut HashMap<String, usize>, names: &mut Vec<String>, s: &str) -> usize {
    if let Some(&id) = map.get(s) {
        return id;
    }
    let id = names.len();
    names.push(s.to_string());
    map.insert(s.to_string(), id);
    id
}

fn main() {
    let bom = fs::read_to_string("bom.csv").unwrap_or_default();
    let costs_txt = fs::read_to_string("costs.csv").unwrap_or_default();

    let mut ids: HashMap<String, usize> = HashMap::new();
    let mut names: Vec<String> = Vec::new();

    // Merge duplicate (parent, child) pairs by summing quantities.
    let mut edges: HashMap<(usize, usize), i128> = HashMap::new();
    for line in bom.lines().skip(1) {
        let f: Vec<&str> = line.split(',').map(|x| x.trim()).collect();
        if f.len() < 3 || f[0].is_empty() || f[1].is_empty() {
            continue;
        }
        let q: i128 = match f[2].parse() {
            Ok(v) => v,
            Err(_) => continue,
        };
        let p = intern(&mut ids, &mut names, f[0]);
        let c = intern(&mut ids, &mut names, f[1]);
        *edges.entry((p, c)).or_insert(0) += q;
    }

    let n = names.len();

    // Purchased-part costs (only parts that appear in the bom matter).
    let mut cost: Vec<Option<i128>> = vec![None; n];
    for line in costs_txt.lines().skip(1) {
        let mut it = line.splitn(2, ',');
        let name = it.next().unwrap_or("").trim();
        let val = it.next().unwrap_or("").trim();
        if let Some(&id) = ids.get(name) {
            if !val.is_empty() {
                cost[id] = Some(parse_cents(val));
            }
        }
    }

    let mut children: Vec<Vec<(usize, i128)>> = vec![Vec::new(); n];
    let mut parents_of: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (&(p, c), &q) in &edges {
        children[p].push((c, q));
        parents_of[c].push(p);
    }
    let is_made: Vec<bool> = children.iter().map(|v| !v.is_empty()).collect();

    // Peel off nodes with no remaining children (Kahn on the reversed graph).
    // Nodes never peeled are exactly those that reach a cycle.
    // Peel order lists every loop-free node after all of its children.
    let mut outdeg: Vec<usize> = children.iter().map(|v| v.len()).collect();
    let mut queue: Vec<usize> = (0..n).filter(|&v| outdeg[v] == 0).collect();
    let mut head = 0;
    let mut removed = vec![false; n];
    while head < queue.len() {
        let v = queue[head];
        head += 1;
        removed[v] = true;
        for &p in &parents_of[v] {
            outdeg[p] -= 1;
            if outdeg[p] == 0 {
                queue.push(p);
            }
        }
    }
    let loopy: Vec<bool> = removed.iter().map(|&r| !r).collect();

    // Costs of loop-free nodes, children before parents.
    let mut val: Vec<i128> = vec![0; n];
    for &v in &queue {
        if is_made[v] {
            let mut s: i128 = 0;
            for &(c, q) in &children[v] {
                s = s.wrapping_add(q.wrapping_mul(val[c]));
            }
            val[v] = s;
        } else {
            val[v] = cost[v].unwrap_or(0);
        }
    }

    let mut made: Vec<usize> = (0..n).filter(|&v| is_made[v]).collect();
    made.sort_by(|a, b| names[*a].cmp(&names[*b]));

    let mut seen = vec![0u32; n];
    let mut stamp: u32 = 0;
    let mut out = String::new();
    for &p in &made {
        if loopy[p] {
            out.push_str(&format!("{} loop\n", names[p]));
            continue;
        }
        stamp += 1;
        seen[p] = stamp;
        let mut stack = vec![p];
        let mut missing: usize = 0;
        while let Some(v) = stack.pop() {
            if is_made[v] {
                for &(c, _) in &children[v] {
                    if seen[c] != stamp {
                        seen[c] = stamp;
                        stack.push(c);
                    }
                }
            } else if cost[v].is_none() {
                missing += 1;
            }
        }
        if missing > 0 {
            out.push_str(&format!("{} incomplete {}\n", names[p], missing));
        } else {
            out.push_str(&format!("{} {}\n", names[p], fmt_cents(val[p])));
        }
    }

    let stdout = io::stdout();
    let mut lock = stdout.lock();
    lock.write_all(out.as_bytes()).unwrap();
    lock.flush().unwrap();
}
