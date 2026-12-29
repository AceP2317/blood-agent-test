use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};

/// Parse a money value like "12.50", "3", "-0.07" into cents.
fn parse_cents(s: &str) -> Option<i128> {
    let s = s.trim();
    let (neg, body) = if let Some(r) = s.strip_prefix('-') {
        (true, r)
    } else if let Some(r) = s.strip_prefix('+') {
        (false, r)
    } else {
        (false, s)
    };
    let (ip, fp) = match body.find('.') {
        Some(i) => (&body[..i], &body[i + 1..]),
        None => (body, ""),
    };
    let int_val: i128 = if ip.is_empty() { 0 } else { ip.parse().ok()? };
    let fb = fp.as_bytes();
    let mut frac: i128 = 0;
    for k in 0..2 {
        let d = if k < fb.len() { fb[k] } else { b'0' };
        if !d.is_ascii_digit() {
            return None;
        }
        frac = frac * 10 + (d - b'0') as i128;
    }
    let v = int_val * 100 + frac;
    Some(if neg { -v } else { v })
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

    // ---- read the bill of materials, summing duplicate (parent, child) rows
    let mut agg: HashMap<(usize, usize), i128> = HashMap::new();
    for line in bom.lines() {
        let f: Vec<&str> = line
            .split(',')
            .map(|x| x.trim().trim_start_matches('\u{feff}').trim())
            .collect();
        if f.len() < 3 || f[0] == "parent" {
            continue;
        }
        if f[0].is_empty() || f[1].is_empty() {
            continue;
        }
        let q: i128 = f[2]
            .parse::<i128>()
            .ok()
            .or_else(|| f[2].parse::<f64>().ok().map(|x| x as i128))
            .unwrap_or(0);
        let p = intern(&mut ids, &mut names, f[0]);
        let c = intern(&mut ids, &mut names, f[1]);
        *agg.entry((p, c)).or_insert(0) += q;
    }

    // ---- read purchased costs
    let mut costmap: HashMap<String, i128> = HashMap::new();
    for line in costs_txt.lines() {
        let f: Vec<&str> = line
            .split(',')
            .map(|x| x.trim().trim_start_matches('\u{feff}').trim())
            .collect();
        if f.len() < 2 || f[0] == "part" || f[0].is_empty() {
            continue;
        }
        if let Some(v) = parse_cents(f[1]) {
            costmap.insert(f[0].to_string(), v);
        }
    }

    let n = names.len();
    let mut adj: Vec<Vec<(usize, i128)>> = vec![Vec::new(); n];
    for (&(p, c), &q) in agg.iter() {
        adj[p].push((c, q));
    }
    let is_made: Vec<bool> = (0..n).map(|v| !adj[v].is_empty()).collect();

    // ---- Tarjan's SCC, iterative. Components are numbered in completion
    // order, so every edge between components goes from a higher number to
    // a lower one.
    const UNSET: usize = usize::MAX;
    let mut index = vec![UNSET; n];
    let mut low = vec![0usize; n];
    let mut on_stack = vec![false; n];
    let mut stack: Vec<usize> = Vec::new();
    let mut comp = vec![UNSET; n];
    let mut ncomp = 0usize;
    let mut counter = 0usize;
    let mut call: Vec<(usize, usize)> = Vec::new();
    for s in 0..n {
        if index[s] != UNSET {
            continue;
        }
        index[s] = counter;
        low[s] = counter;
        counter += 1;
        stack.push(s);
        on_stack[s] = true;
        call.push((s, 0));
        while !call.is_empty() {
            let top = call.len() - 1;
            let (v, ei) = call[top];
            if ei < adj[v].len() {
                call[top].1 += 1;
                let w = adj[v][ei].0;
                if index[w] == UNSET {
                    index[w] = counter;
                    low[w] = counter;
                    counter += 1;
                    stack.push(w);
                    on_stack[w] = true;
                    call.push((w, 0));
                } else if on_stack[w] {
                    if index[w] < low[v] {
                        low[v] = index[w];
                    }
                }
            } else {
                call.pop();
                if low[v] == index[v] {
                    loop {
                        let w = stack.pop().unwrap();
                        on_stack[w] = false;
                        comp[w] = ncomp;
                        if w == v {
                            break;
                        }
                    }
                    ncomp += 1;
                }
                if let Some(&(u, _)) = call.last() {
                    if low[v] < low[u] {
                        low[u] = low[v];
                    }
                }
            }
        }
    }

    let mut members: Vec<Vec<usize>> = vec![Vec::new(); ncomp];
    for v in 0..n {
        members[comp[v]].push(v);
    }

    // A component is cyclic if it has more than one node or a self edge.
    let mut cyc = vec![false; ncomp];
    for c in 0..ncomp {
        if members[c].len() > 1 {
            cyc[c] = true;
        }
    }
    for v in 0..n {
        if adj[v].iter().any(|&(w, _)| w == v) {
            cyc[comp[v]] = true;
        }
    }

    // tainted[c]: some part reachable from component c lies on a cycle.
    let mut tainted: Vec<bool> = Vec::with_capacity(ncomp);
    for c in 0..ncomp {
        let mut t = cyc[c];
        if !t {
            'outer: for &v in &members[c] {
                for &(w, _) in &adj[v] {
                    if comp[w] != c && tainted[comp[w]] {
                        t = true;
                        break 'outer;
                    }
                }
            }
        }
        tainted.push(t);
    }

    // ---- purchased parts with no cost get an index for bitsets
    let mut missing_idx = vec![UNSET; n];
    let mut num_missing = 0usize;
    for v in 0..n {
        if !is_made[v] && !costmap.contains_key(&names[v]) {
            missing_idx[v] = num_missing;
            num_missing += 1;
        }
    }
    let words = (num_missing + 63) / 64;

    // Made parts get a row of bitsets, one bit per missing purchased part.
    let mut made_row = vec![UNSET; n];
    let mut num_made = 0usize;
    for v in 0..n {
        if is_made[v] {
            made_row[v] = num_made;
            num_made += 1;
        }
    }
    let mut bits = vec![0u64; num_made * words];

    let mut cost = vec![0i128; n];
    for v in 0..n {
        if !is_made[v] {
            if let Some(&c) = costmap.get(&names[v]) {
                cost[v] = c;
            }
        }
    }

    // Process components sinks first. Untainted components are single
    // nodes with no cycle, and all their children are already done.
    for c in 0..ncomp {
        if tainted[c] {
            continue;
        }
        let v = members[c][0];
        if !is_made[v] {
            continue;
        }
        let vr = made_row[v];
        let mut total: i128 = 0;
        for &(w, q) in &adj[v] {
            if is_made[w] {
                let wr = made_row[w];
                for k in 0..words {
                    let x = bits[wr * words + k];
                    bits[vr * words + k] |= x;
                }
            } else if missing_idx[w] != UNSET {
                let k = missing_idx[w];
                bits[vr * words + k / 64] |= 1u64 << (k % 64);
            }
            total = total.wrapping_add(q.wrapping_mul(cost[w]));
        }
        cost[v] = total;
    }

    // ---- output, made parts in ascending order
    let mut made: Vec<usize> = (0..n).filter(|&v| is_made[v]).collect();
    made.sort_by(|&a, &b| names[a].cmp(&names[b]));

    let mut out = String::new();
    for v in made {
        let line = if tainted[comp[v]] {
            format!("{} loop", names[v])
        } else {
            let r = made_row[v];
            let cnt: u32 = (0..words).map(|k| bits[r * words + k].count_ones()).sum();
            if cnt > 0 {
                format!("{} incomplete {}", names[v], cnt)
            } else {
                format!("{} {}", names[v], fmt_cents(cost[v]))
            }
        };
        out.push_str(&line);
        out.push('\n');
    }

    let stdout = io::stdout();
    let mut lock = stdout.lock();
    lock.write_all(out.as_bytes()).unwrap();
    lock.flush().unwrap();
}
