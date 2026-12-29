use std::collections::HashMap;
use std::io::Write;

fn read(name: &str) -> String {
    let text = std::fs::read_to_string(name).unwrap_or_else(|e| panic!("{}: {}", name, e));
    text.trim_start_matches('\u{feff}').to_string()
}

/// Data rows of a CSV file: header and blank lines skipped, fields trimmed.
fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .skip(1)
        .map(|l| l.split(',').map(|f| f.trim()).collect())
}

#[derive(Default)]
struct Graph<'a> {
    ids: HashMap<&'a str, usize>,
    names: Vec<&'a str>,
    children: Vec<Vec<(usize, i128)>>,
    parents_left: Vec<usize>,
}

impl<'a> Graph<'a> {
    fn id(&mut self, name: &'a str) -> usize {
        if let Some(&i) = self.ids.get(name) {
            return i;
        }
        let i = self.names.len();
        self.ids.insert(name, i);
        self.names.push(name);
        self.children.push(Vec::new());
        self.parents_left.push(0);
        i
    }
}

fn main() {
    let bom = read("bom.csv");
    let demand = read("demand.csv");
    let mut g = Graph::default();

    for r in rows(&bom) {
        let p = g.id(r[0]);
        let c = g.id(r[1]);
        let q: i128 = r[2].parse().expect("bad bom qty");
        g.children[p].push((c, q));
        g.parents_left[c] += 1;
    }
    let mut asked = Vec::new();
    for r in rows(&demand) {
        let q: i128 = r[1].parse().expect("bad demand qty");
        asked.push((g.id(r[0]), q));
    }

    let n = g.names.len();
    let mut need = vec![0i128; n];
    // None means the demand does not reach the part.
    let mut level: Vec<Option<u32>> = vec![None; n];
    for (i, q) in asked {
        need[i] += q;
        level[i] = Some(0);
    }

    // Topological order: a part is handled only after all of its parents.
    let mut ready: Vec<usize> = (0..n).filter(|&i| g.parents_left[i] == 0).collect();
    while let Some(p) = ready.pop() {
        for &(c, q) in &g.children[p] {
            if let Some(l) = level[p] {
                need[c] += need[p] * q;
                level[c] = level[c].max(Some(l + 1));
            }
            g.parents_left[c] -= 1;
            if g.parents_left[c] == 0 {
                ready.push(c);
            }
        }
    }

    let mut out: Vec<(&str, i128, u32)> = (0..n)
        .filter(|&i| g.children[i].is_empty())
        .filter_map(|i| level[i].map(|l| (g.names[i], need[i], l)))
        .collect();
    out.sort();

    let mut text = String::new();
    for (name, q, l) in out {
        text.push_str(&format!("{},{},{}\n", name, q, l));
    }
    std::io::stdout().write_all(text.as_bytes()).expect("write failed");
}
