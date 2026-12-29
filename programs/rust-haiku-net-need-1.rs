use std::collections::HashMap;
use std::fs;
use std::io::{self, BufWriter, Write};

fn read_rows(name: &str) -> Vec<Vec<String>> {
    let bytes = fs::read(name).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let mut rows = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if i == 0 {
            // header line
            continue;
        }
        let line = line.trim_start_matches('\u{feff}');
        if line.trim().is_empty() {
            continue;
        }
        let fields: Vec<String> = line.split(',').map(|f| f.trim().to_string()).collect();
        if fields.len() >= 2 {
            rows.push(fields);
        }
    }
    rows
}

struct Interner {
    ids: HashMap<String, usize>,
    names: Vec<String>,
}

impl Interner {
    fn new() -> Self {
        Interner {
            ids: HashMap::new(),
            names: Vec::new(),
        }
    }

    fn id(&mut self, s: &str) -> usize {
        if let Some(&i) = self.ids.get(s) {
            return i;
        }
        let i = self.names.len();
        self.ids.insert(s.to_string(), i);
        self.names.push(s.to_string());
        i
    }
}

fn parse_qty(s: &str) -> i128 {
    s.parse::<i128>().unwrap_or(0)
}

fn main() {
    let mut interner = Interner::new();

    // BOM edges: (parent, child, qty). Duplicate pairs are kept as separate
    // entries; their quantities add up during propagation.
    let mut edges: Vec<(usize, usize, i128)> = Vec::new();
    for row in read_rows("bom.csv") {
        let p = interner.id(&row[0]);
        let c = interner.id(&row[1]);
        let q = if row.len() >= 3 { parse_qty(&row[2]) } else { 0 };
        edges.push((p, c, q));
    }

    let stock_rows = read_rows("stock.csv");
    let mut stock_entries: Vec<(usize, i128)> = Vec::new();
    for row in &stock_rows {
        let p = interner.id(&row[0]);
        stock_entries.push((p, parse_qty(&row[1])));
    }

    let demand_rows = read_rows("demand.csv");
    let mut demand_entries: Vec<(usize, i128)> = Vec::new();
    for row in &demand_rows {
        let p = interner.id(&row[0]);
        let q = if row.len() >= 2 { parse_qty(&row[1]) } else { 0 };
        demand_entries.push((p, q));
    }

    let n = interner.names.len();

    let mut stock = vec![0i128; n];
    for (p, q) in stock_entries {
        stock[p] += q;
    }

    let mut gross = vec![0i128; n];
    for (p, q) in demand_entries {
        gross[p] += q;
    }

    // Adjacency: children[u] = list of (child, qty); indeg counts edge occurrences.
    let mut children: Vec<Vec<(usize, i128)>> = vec![Vec::new(); n];
    let mut indeg = vec![0usize; n];
    for &(p, c, q) in &edges {
        children[p].push((c, q));
        indeg[c] += 1;
    }

    // Kahn's algorithm: a part is processed only after all its parents,
    // so its gross need is complete when it is reached.
    let mut queue: Vec<usize> = (0..n).filter(|&v| indeg[v] == 0).collect();
    let mut net = vec![0i128; n];
    let mut head = 0;
    while head < queue.len() {
        let u = queue[head];
        head += 1;

        let g = gross[u];
        let nu = (g - stock[u]).max(0);
        net[u] = nu;

        if nu != 0 {
            for &(c, q) in &children[u] {
                gross[c] += nu * q;
            }
        }
        for &(c, _) in &children[u] {
            indeg[c] -= 1;
            if indeg[c] == 0 {
                queue.push(c);
            }
        }
    }

    let mut out: Vec<usize> = (0..n).filter(|&v| gross[v] > 0).collect();
    out.sort_by(|&a, &b| interner.names[a].cmp(&interner.names[b]));

    let stdout = io::stdout();
    let mut w = BufWriter::new(stdout.lock());
    for v in out {
        let g = gross[v];
        let nt = net[v];
        let s = g - nt;
        writeln!(w, "{} gross {} stock {} net {}", interner.names[v], g, s, nt).unwrap();
    }
    w.flush().unwrap();
}
