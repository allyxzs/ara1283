//! Minimal JSON helpers (no external crates): parse meeting objects.
use crate::nucleo::Meeting;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

/// Read a JSON string starting at the opening quote; returns (value, rest).
fn read_string(s: &str) -> Option<(String, &str)> {
    let s = s.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = s.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some((out, &s[i + 1..])),
            '\\' => match chars.next() {
                Some((_, 'n')) => out.push('\n'),
                Some((_, 't')) => out.push('\t'),
                Some((_, other)) => out.push(other),
                None => return None,
            },
            _ => out.push(c),
        }
    }
    None
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    read_string(rest).map(|(v, _)| v)
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

fn field_str_array(obj: &str, key: &str) -> Vec<String> {
    let pat = format!("\"{}\"", key);
    let Some(i) = obj.find(&pat) else {
        return Vec::new();
    };
    let rest = obj[i + pat.len()..].trim_start();
    let Some(rest) = rest.strip_prefix(':') else {
        return Vec::new();
    };
    let rest = rest.trim_start();
    let Some(mut rest) = rest.strip_prefix('[') else {
        return Vec::new();
    };
    let mut out = Vec::new();
    loop {
        rest = rest.trim_start().trim_start_matches(',').trim_start();
        if rest.starts_with(']') || rest.is_empty() {
            break;
        }
        match read_string(rest) {
            Some((v, tail)) => {
                out.push(v);
                rest = tail;
            }
            None => break,
        }
    }
    out
}

/// Parse {"meetings":[{...}, ...]} (also accepts a bare array).
/// Object splitting ignores braces inside strings.
pub fn parse_meetings(input: &str) -> Result<Vec<Meeting>, String> {
    let body = match input.find('[') {
        Some(i) => &input[i + 1..],
        None => input,
    };
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    let mut in_str = false;
    let mut escaped = false;
    for (i, c) in body.char_indices() {
        if in_str {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        match c {
            '"' => in_str = true,
            '{' => {
                if depth == 0 {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    if let Some(s) = start.take() {
                        let obj = &body[s..=i];
                        if let Some(title) = field_str(obj, "title") {
                            out.push(Meeting {
                                title,
                                participants: field_num(obj, "participants")
                                    .ok_or("missing participants")?
                                    as u32,
                                duration_min: field_num(obj, "duration_min")
                                    .ok_or("missing duration_min")?
                                    as u32,
                                recurrence: field_str(obj, "recurrence")
                                    .unwrap_or_else(|| "once".into()),
                                agenda: field_str_array(obj, "agenda"),
                                notes: field_str_array(obj, "notes"),
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no meetings found".into());
    }
    Ok(out)
}
