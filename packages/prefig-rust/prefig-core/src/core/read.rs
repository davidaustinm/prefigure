//! Port of prefig/core/read.py: load CSV data into the namespace as a table
//! (a dict of column-name → array), where numeric cells become numbers unless
//! the column is listed in `string-columns`.

use crate::core::diagram::Diagram;
use crate::value::Value;
use crate::xml::El;
use indexmap::IndexMap;
use std::collections::HashSet;

pub fn read(element: &El, diagram: &mut Diagram, _parent: &El, _outline_group: Option<&El>) {
    let Some(filename) = element.borrow().get("filename") else {
        log::error!("A <read> element needs a @filename attribute");
        return;
    };
    // resolve the path exactly like Python: data/ prefix under pretext,
    // otherwise relative to the external root if one is set
    let path = if diagram.get_environment() == "pretext" {
        format!("data/{filename}")
    } else if let Some(root) = diagram.get_external() {
        let root = root.trim_end_matches('/');
        format!("{root}/{filename}")
    } else {
        filename
    };

    let Some(name) = element.borrow().get("name") else {
        log::error!("A <read> element needs a @name attribute");
        return;
    };
    let filetype = element.borrow().get_or("type", "csv");
    if filetype == "csv" {
        load_csv(element, diagram, &path, &name);
    }
}

fn load_csv(element: &El, diagram: &mut Diagram, path: &str, name: &str) {
    let delimiter = element
        .borrow()
        .get_or("delimiter", ",")
        .chars()
        .next()
        .unwrap_or(',');
    let quotechar = element
        .borrow()
        .get_or("quotechar", "'")
        .chars()
        .next()
        .unwrap_or('\'');
    let str_cols_attr = element.borrow().get_or("string-columns", "[]");
    let str_cols: HashSet<String> = diagram
        .ctx
        .valid_eval(&str_cols_attr)
        .ok()
        .and_then(|v| match v {
            Value::Array(items) => Some(items.iter().map(|i| i.to_py_str()).collect()),
            _ => None,
        })
        .unwrap_or_default();

    let Some(bytes) = diagram.files.read(path) else {
        log::error!("Unable to read the data file {path}");
        return;
    };
    let Ok(content) = String::from_utf8(bytes) else {
        log::error!("The data file {path} is not UTF-8 text");
        return;
    };

    let mut rows = parse_csv(&content, delimiter, quotechar);
    if rows.is_empty() {
        return;
    }
    let headers = rows.remove(0);

    // one column per header, preserving header order (like the dict)
    let mut columns: IndexMap<String, Vec<Value>> = IndexMap::new();
    for header in &headers {
        columns.entry(header.clone()).or_default();
    }
    for row in &rows {
        for (i, header) in headers.iter().enumerate() {
            let cell = row.get(i).cloned().unwrap_or_default();
            let value = if str_cols.contains(header) {
                Value::Str(cell)
            } else {
                // Python: float(cell), falling back to the string
                match py_float(&cell) {
                    Some(n) => Value::Num(n),
                    None => Value::Str(cell),
                }
            };
            columns.get_mut(header).expect("header column").push(value);
        }
    }

    let table: IndexMap<String, Value> = columns
        .into_iter()
        .map(|(k, v)| (k, Value::Array(v)))
        .collect();
    diagram.ctx.enter_namespace(name, Value::Dict(table));
}

/// Python's float(): unlike Rust's parse, it allows space around the number, as
/// in the second column of `1, 2`, and an underscore between two digits.
fn py_float(cell: &str) -> Option<f64> {
    let number = cell.trim();
    if !number.contains('_') {
        return number.parse().ok();
    }
    let chars: Vec<char> = number.chars().collect();
    let digit = |i: usize| chars.get(i).is_some_and(char::is_ascii_digit);
    let separates = |i: usize| i > 0 && digit(i - 1) && digit(i + 1);
    if (0..chars.len()).any(|i| chars[i] == '_' && !separates(i)) {
        return None;
    }
    number.replace('_', "").parse().ok()
}

/// Minimal CSV reader matching Python's csv.reader for the single-char
/// delimiter / quotechar used here: a field may be wrapped in the quote char,
/// inside which a doubled quote is a literal quote and the delimiter and line
/// breaks are data. A quote char anywhere else, like the apostrophe in `it's`,
/// is data too.
fn parse_csv(content: &str, delimiter: char, quotechar: char) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut field = String::new();
    let mut row: Vec<String> = Vec::new();
    let mut in_quotes = false;
    // nothing of the current field has been read, not even an opening quote
    let mut at_start = true;
    // nothing of the current line has been read; a blank line is skipped, as
    // Python's load_csv does
    let mut line_is_blank = true;
    let mut chars = content.chars().peekable();

    while let Some(c) = chars.next() {
        if !in_quotes && (c == '\n' || c == '\r') {
            if c == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            if !line_is_blank {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            at_start = true;
            line_is_blank = true;
            continue;
        }
        line_is_blank = false;
        if in_quotes {
            if c != quotechar {
                field.push(c);
            } else if chars.peek() == Some(&quotechar) {
                field.push(quotechar);
                chars.next();
            } else {
                in_quotes = false;
            }
        } else if c == quotechar && at_start {
            in_quotes = true;
            at_start = false;
        } else if c == delimiter {
            row.push(std::mem::take(&mut field));
            at_start = true;
        } else {
            field.push(c);
            at_start = false;
        }
    }
    // a last line with no newline
    if !line_is_blank {
        row.push(field);
        rows.push(row);
    }
    rows
}
