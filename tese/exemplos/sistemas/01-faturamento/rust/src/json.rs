
pub fn string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn optional_string(s: Option<&str>) -> String {
    s.map(string).unwrap_or_else(|| "null".to_string())
}

pub fn number(n: i64) -> String { n.to_string() }

pub fn array(items: &[String], indent: usize) -> String {
    if items.is_empty() { return "[]".to_string(); }
    let pad = " ".repeat(indent + 4);
    let close = " ".repeat(indent + 2);
    let body = items.iter().map(|s| format!("{pad}{s}")).collect::<Vec<_>>().join(",\n");
    format!("[\n{body}\n{close}]")
}

pub fn object(fields: &[(&str, String)], indent: usize) -> String {
    if fields.is_empty() { return "{}".to_string(); }
    let pad = " ".repeat(indent + 2);
    let close = " ".repeat(indent);
    let body = fields.iter()
        .map(|(k, v)| format!("{pad}{}: {}", string(k), v))
        .collect::<Vec<_>>().join(",\n");
    format!("{{\n{body}\n{close}}}")
}

pub fn pretty(value: String) -> String {
    format!("{value}\n")
}
