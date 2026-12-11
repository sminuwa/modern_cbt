//! Minimal CSV helpers for roster / question import-export.

use std::collections::HashMap;

/// Canonical question CSV columns — export, import, and template must share this order.
pub fn question_headers() -> Vec<&'static str> {
    vec![
        "type",
        "stem",
        "marks",
        "difficulty",
        "status",
        "bank",
        "topic",
        "course_code",
        "tags",
        "explanation",
        "option_a",
        "option_b",
        "option_c",
        "option_d",
        "option_e",
        "option_f",
        "correct",
        "accepted_answers",
        "match_pairs",
        "order_items",
        "essay_min_words",
        "essay_max_words",
        "essay_notes",
    ]
}

/// Canonical candidate CSV columns — export, import, and template must share this order.
pub fn candidate_headers() -> Vec<&'static str> {
    vec![
        "candidate_number",
        "first_name",
        "last_name",
        "other_names",
        "email",
        "phone",
        "gender",
        "candidate_type",
        "status",
        "programme_code",
        "department_code",
        "level_code",
        "entry_session_code",
    ]
}

/// Sample rows for the downloadable candidate import template.
pub fn candidate_template_rows() -> Vec<Vec<&'static str>> {
    vec![vec![
        "FCT/CSC/25/1001",
        "Ada",
        "Lovelace",
        "",
        "ada@example.com",
        "08012345678",
        "female",
        "student",
        "active",
        "ND-CSC",
        "CSC",
        "ND1",
        "2025/2026",
    ]]
}

/// Sample rows for the downloadable import template (same shape as export).
pub fn question_template_rows() -> Vec<Vec<&'static str>> {
    vec![
        vec![
            "single_choice",
            "What is the capital of Nigeria?",
            "1",
            "easy",
            "draft",
            "CSC101 Question Bank",
            "Introduction",
            "CSC101",
            "geo",
            "",
            "Lagos",
            "Abuja",
            "Kano",
            "Ibadan",
            "",
            "",
            "B",
            "",
            "",
            "",
            "",
            "",
            "",
        ],
        vec![
            "matching",
            "Match each term",
            "2",
            "medium",
            "draft",
            "CSC101 Question Bank",
            "Introduction",
            "CSC101",
            "matching",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "HTML=Markup | CSS=Styling",
            "",
            "",
            "",
            "",
        ],
    ]
}

pub fn parse(text: &str) -> Result<(Vec<String>, Vec<HashMap<String, String>>), String> {
    let rows = parse_rows(text);
    if rows.is_empty() {
        return Err("CSV is empty.".into());
    }
    let headers: Vec<String> = rows[0]
        .iter()
        .map(|h| normalize_header(h))
        .collect();
    if headers.iter().all(|h| h.is_empty()) {
        return Err("CSV header row is empty.".into());
    }

    let mut out = Vec::new();
    for (index, cells) in rows.into_iter().enumerate().skip(1) {
        if cells.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        let mut map = HashMap::new();
        for (i, header) in headers.iter().enumerate() {
            if header.is_empty() {
                continue;
            }
            let value = cells.get(i).map(|s| s.trim().to_string()).unwrap_or_default();
            map.insert(header.clone(), value);
        }
        if map.values().all(|v| v.is_empty()) {
            continue;
        }
        map.insert("__row".into(), (index + 1).to_string());
        out.push(map);
    }
    Ok((headers, out))
}

pub fn get<'a>(row: &'a HashMap<String, String>, keys: &[&str]) -> Option<&'a str> {
    for key in keys {
        if let Some(value) = row.get(*key) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
    }
    None
}

pub fn escape(value: &str) -> String {
    if value.contains(',') || value.contains('"') || value.contains('\n') || value.contains('\r') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

pub fn join_row(cells: &[String]) -> String {
    cells.iter().map(|c| escape(c)).collect::<Vec<_>>().join(",")
}

fn normalize_header(raw: &str) -> String {
    raw.trim()
        .trim_start_matches('\u{feff}')
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect::<String>()
        .trim_matches('_')
        .to_string()
}

fn parse_rows(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(ch);
            }
            continue;
        }

        match ch {
            '"' => in_quotes = true,
            ',' => {
                row.push(std::mem::take(&mut field));
            }
            '\r' => {}
            '\n' => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            _ => field.push(ch),
        }
    }

    if in_quotes || !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }

    rows
}
