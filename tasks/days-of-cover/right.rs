// wrong: h < 10 * u => h <= 10 * u
use std::fs::read_to_string;

fn fields(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut quoted = false;
    let mut it = line.chars().peekable();
    while let Some(c) = it.next() {
        if quoted && c == '"' {
            if it.peek() == Some(&'"') {
                it.next();
                out.last_mut().unwrap().push('"');
            } else {
                quoted = false;
            }
        } else if quoted {
            out.last_mut().unwrap().push(c);
        } else if c == '"' {
            quoted = true;
        } else if c == ',' {
            out.push(String::new());
        } else {
            out.last_mut().unwrap().push(c);
        }
    }
    out
}

fn main() {
    let text = read_to_string("stock.csv").unwrap();
    let (mut low, mut all) = (Vec::new(), 0);
    for line in text.lines().skip(1) {
        let c = fields(line);
        all += 1;
        let h: i64 = c[2].parse::<i64>().unwrap().max(0);
        let u: i64 = c[3].parse().unwrap();
        if u > 0 && h < 10 * u {
            low.push((c[0].clone(), c[1].clone(), h, u));
        }
    }
    low.sort_by(|a, b| (a.2 * b.3).cmp(&(b.2 * a.3)).then(a.0.cmp(&b.0)));
    for (p, d, h, u) in &low {
        let t = h * 10 / u;
        println!("{}|{}|{}.{}", p, d, t / 10, t % 10);
    }
    println!("{} of {} parts under 10 days", low.len(), all);
}
