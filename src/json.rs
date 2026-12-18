//! Minimal JSON helpers (no external crates): parse object lists, escape strings.
use crate::nucleo::Kbo;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    // Match the key followed by ':' so "a" does not match inside other keys.
    let pat = format!("\"{}\"", key);
    let mut from = 0;
    loop {
        let i = obj[from..].find(&pat)? + from + pat.len();
        if let Some(rest) = obj[i..].trim_start().strip_prefix(':') {
            let rest = rest.trim_start();
            let mut end = 0;
            for (j, c) in rest.char_indices() {
                if c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+' {
                    end = j + c.len_utf8();
                } else {
                    break;
                }
            }
            return rest[..end].parse().ok();
        }
        from = i;
    }
}

/// Parse {"objects":[{...}, ...]} (also accepts a bare array).
/// Each object: {"name":"Pluto","a":39.48,"e":0.249,"i":17.16}
pub fn parse_objects(input: &str) -> Result<Vec<Kbo>, String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 { start = Some(i); }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(name) = field_str(obj, "name") {
                            out.push(Kbo {
                                name,
                                a: field_num(obj, "a").ok_or("missing a")?,
                                e: field_num(obj, "e").ok_or("missing e")?,
                                i: field_num(obj, "i").ok_or("missing i")?,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no objects found".into());
    }
    Ok(out)
}
