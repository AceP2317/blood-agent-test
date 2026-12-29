// wrong: out.push('"'); rest = &rest[i + 1..]; => out.push_str("\"*\""); break;
use std::collections::HashMap;
use std::fs::read_to_string;

fn unquote(text: &str) -> String {
    let (mut out, mut rest) = (String::new(), text);
    while let Some(i) = rest.find('"') {
        out.push_str(&rest[..i]);
        match rest[i + 1..].find('"') {
            Some(j) => {
                out.push_str("\"*\"");
                rest = &rest[i + j + 2..];
            }
            None => {
                out.push('"'); rest = &rest[i + 1..];
            }
        }
    }
    out + rest
}

fn shape(text: &str) -> String {
    let (mut out, mut in_run) = (String::new(), false);
    for c in unquote(text).chars() {
        if !c.is_ascii_digit() {
            out.push(c);
        } else if !in_run {
            out.push('#');
        }
        in_run = c.is_ascii_digit();
    }
    out
}

fn main() {
    let text = read_to_string("app.log").unwrap();
    let mut seen: HashMap<(String, &str), i64> = HashMap::new();
    for line in text.lines() {
        let w: Vec<&str> = line.splitn(3, ' ').collect();
        if w[1] != "INFO" {
            *seen.entry((shape(w[2]), w[1])).or_insert(0) += 1;
        }
    }
    let mut v: Vec<_> = seen.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for ((s, level), n) in v.iter().take(5) {
        println!("{:5} {} {}", n, level, s);
    }
}
