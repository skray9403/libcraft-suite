//! Pure-Rust spreadsheet model, `.xlsx` / `.csv` reader & writer, and formula evaluator
//! for LibGrid across Android (JNI) and Fedora (GTK4).

use std::io::{Cursor, Read, Write};

use quick_xml::events::Event;
use quick_xml::Reader;
use serde::{Deserialize, Serialize};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GridSheet {
    pub name: String,
    pub rows: Vec<Vec<String>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GridDocument {
    pub title: String,
    pub rows: Vec<Vec<String>>,
    #[serde(default)]
    pub sheets: Vec<GridSheet>,
    #[serde(default)]
    pub active_sheet: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EvaluatedGrid {
    pub title: String,
    pub rows: Vec<Vec<String>>,
    pub evaluated: Vec<Vec<String>>,
    pub row_count: usize,
    pub col_count: usize,
}

impl GridDocument {
    pub fn sample() -> Self {
        let budget_rows = vec![
            vec!["Category".into(), "Owner".into(), "Budget".into(), "Status".into()],
            vec!["Cloud CI".into(), "Infra".into(), "1200".into(), "On Track".into()],
            vec!["Design Ops".into(), "Studio".into(), "2400".into(), "Active".into()],
            vec!["Mobile QA".into(), "Android".into(), "900".into(), "Active".into()],
            vec!["Total".into(), "All".into(), "=SUM(C2:C4)".into(), "Under Budget".into()],
            vec!["Average".into(), "Per Team".into(), "=AVERAGE(C2:C4)".into(), "Target".into()],
        ];
        let summary_rows = vec![
            vec!["Metric".into(), "Q4".into(), "Target".into(), "Notes".into()],
            vec!["Teams".into(), "3".into(), "3".into(), "On track".into()],
            vec!["Cap".into(), "5000".into(), "5000".into(), "USD".into()],
        ];
        Self {
            title: "Q4_Budget_2026.xlsx".into(),
            rows: budget_rows.clone(),
            sheets: vec![
                GridSheet { name: "Q4 Budget".into(), rows: budget_rows },
                GridSheet { name: "Summary".into(), rows: summary_rows },
            ],
            active_sheet: 0,
        }
    }

    pub fn sync_active_sheet(&mut self) {
        if self.sheets.is_empty() {
            self.sheets.push(GridSheet {
                name: "Sheet1".into(),
                rows: self.rows.clone(),
            });
            self.active_sheet = 0;
        } else {
            let idx = self.active_sheet.min(self.sheets.len() - 1);
            self.active_sheet = idx;
            self.sheets[idx].rows = self.rows.clone();
        }
    }

    pub fn switch_sheet(&mut self, idx: usize) {
        self.sync_active_sheet();
        if idx < self.sheets.len() {
            self.active_sheet = idx;
            self.rows = self.sheets[idx].rows.clone();
            self.normalize();
        }
    }

    pub fn add_sheet(&mut self, name: impl Into<String>) -> usize {
        self.sync_active_sheet();
        let idx = self.sheets.len();
        self.sheets.push(GridSheet {
            name: name.into(),
            rows: vec![vec![String::new(); 4]; 4],
        });
        self.switch_sheet(idx);
        idx
    }

    pub fn normalize(&mut self) {
        let max_cols = self.rows.iter().map(|r| r.len()).max().unwrap_or(4).max(4);
        for row in &mut self.rows {
            while row.len() < max_cols {
                row.push(String::new());
            }
        }
        if self.rows.is_empty() {
            self.rows.push(vec![String::new(); max_cols]);
        }
    }

    pub fn evaluate(&self) -> EvaluatedGrid {
        let mut norm = self.clone();
        norm.normalize();
        let row_count = norm.rows.len();
        let col_count = norm.rows.first().map(|r| r.len()).unwrap_or(0);
        let mut evaluated = vec![vec![String::new(); col_count]; row_count];

        for r in 0..row_count {
            for c in 0..col_count {
                evaluated[r][c] = eval_cell(&norm.rows, r, c, 0);
            }
        }

        EvaluatedGrid {
            title: norm.title,
            rows: norm.rows,
            evaluated,
            row_count,
            col_count,
        }
    }

    pub fn from_csv(title: impl Into<String>, csv: &str) -> Self {
        let mut rows = Vec::new();
        for line in csv.lines() {
            if line.trim().is_empty() {
                continue;
            }
            rows.push(parse_csv_line(line));
        }
        let mut doc = Self {
            title: title.into(),
            rows: rows.clone(),
            sheets: vec![GridSheet {
                name: "Sheet1".into(),
                rows,
            }],
            active_sheet: 0,
        };
        doc.normalize();
        doc
    }

    pub fn open_xlsx_bytes(bytes: &[u8], title: impl Into<String>) -> Result<Self, String> {
        let mut archive =
            ZipArchive::new(Cursor::new(bytes)).map_err(|e| format!("Invalid .xlsx archive: {e}"))?;

        let shared_strings = if let Ok(mut ss) = archive.by_name("xl/sharedStrings.xml") {
            let mut xml = String::new();
            ss.read_to_string(&mut xml).map_err(|e| e.to_string())?;
            parse_shared_strings(&xml)
        } else {
            Vec::new()
        };

        let sheet_names = if let Ok(mut wb) = archive.by_name("xl/workbook.xml") {
            let mut xml = String::new();
            let _ = wb.read_to_string(&mut xml);
            parse_workbook_sheet_names(&xml)
        } else {
            Vec::new()
        };

        let mut sheets = Vec::new();
        for idx in 1..=16_usize {
            let path = format!("xl/worksheets/sheet{idx}.xml");
            let Ok(mut sheet_file) = archive.by_name(&path) else {
                break;
            };
            let mut sheet_xml = String::new();
            sheet_file
                .read_to_string(&mut sheet_xml)
                .map_err(|e| format!("Failed reading {path}: {e}"))?;
            let rows = parse_sheet_xml(&sheet_xml, &shared_strings)?;
            let name = sheet_names
                .get(idx - 1)
                .cloned()
                .unwrap_or_else(|| format!("Sheet{idx}"));
            sheets.push(GridSheet { name, rows });
        }

        if sheets.is_empty() {
            return Err("Missing xl/worksheets/sheet1.xml".to_string());
        }

        let rows = sheets[0].rows.clone();
        let mut doc = Self {
            title: title.into(),
            rows,
            sheets,
            active_sheet: 0,
        };
        doc.normalize();
        Ok(doc)
    }

    pub fn to_xlsx_bytes(&self) -> Result<Vec<u8>, String> {
        let mut copy = self.clone();
        copy.sync_active_sheet();

        let mut buf = Cursor::new(Vec::new());
        {
            let mut zip = ZipWriter::new(&mut buf);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

            zip.start_file("[Content_Types].xml", opts).map_err(|e| e.to_string())?;
            zip.write_all(render_content_types(copy.sheets.len()).as_bytes())
                .map_err(|e| e.to_string())?;

            zip.start_file("_rels/.rels", opts).map_err(|e| e.to_string())?;
            zip.write_all(XLSX_ROOT_RELS.as_bytes()).map_err(|e| e.to_string())?;

            zip.start_file("xl/workbook.xml", opts).map_err(|e| e.to_string())?;
            zip.write_all(render_workbook_xml(&copy.sheets).as_bytes())
                .map_err(|e| e.to_string())?;

            zip.start_file("xl/_rels/workbook.xml.rels", opts).map_err(|e| e.to_string())?;
            zip.write_all(render_workbook_rels(copy.sheets.len()).as_bytes())
                .map_err(|e| e.to_string())?;

            for (i, sheet) in copy.sheets.iter().enumerate() {
                let mut temp = GridDocument {
                    title: copy.title.clone(),
                    rows: sheet.rows.clone(),
                    sheets: Vec::new(),
                    active_sheet: 0,
                };
                temp.normalize();
                let eval = temp.evaluate();
                let path = format!("xl/worksheets/sheet{}.xml", i + 1);
                zip.start_file(path, opts).map_err(|e| e.to_string())?;
                let sheet_xml = render_sheet_xml(&eval.rows, &eval.evaluated);
                zip.write_all(sheet_xml.as_bytes()).map_err(|e| e.to_string())?;
            }

            zip.finish().map_err(|e| e.to_string())?;
        }
        Ok(buf.into_inner())
    }
}

fn eval_cell(rows: &[Vec<String>], r: usize, c: usize, depth: usize) -> String {
    if depth > 12 {
        return "#CYCLE!".into();
    }
    let Some(raw) = rows.get(r).and_then(|row| row.get(c)) else {
        return String::new();
    };
    let trimmed = raw.trim();
    if let Some(expr) = trimmed.strip_prefix('=') {
        match eval_formula(rows, expr.trim(), depth + 1) {
            Ok(num) => format_number(num),
            Err(err) => err,
        }
    } else {
        raw.clone()
    }
}

fn eval_cell_num(rows: &[Vec<String>], r: usize, c: usize, depth: usize) -> Result<Option<f64>, String> {
    let s = eval_cell(rows, r, c, depth);
    if s.starts_with('#') {
        return Err(s);
    }
    Ok(parse_numeric(&s))
}

fn parse_numeric(s: &str) -> Option<f64> {
    let cleaned: String = s
        .trim()
        .chars()
        .filter(|&ch| ch != '$' && ch != ',' && ch != ' ')
        .collect();
    if cleaned.is_empty() {
        return None;
    }
    cleaned.parse::<f64>().ok()
}

fn format_number(n: f64) -> String {
    if !n.is_finite() {
        return "#DIV/0!".into();
    }
    if (n - n.round()).abs() < 1e-9 {
        format!("{}", n.round() as i64)
    } else {
        let s = format!("{n:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn parse_cell_ref(token: &str) -> Option<(usize, usize)> {
    let t = token.trim().trim_start_matches('$');
    let mut col_str = String::new();
    let mut row_str = String::new();
    for ch in t.chars() {
        if ch == '$' {
            continue;
        }
        if ch.is_ascii_alphabetic() && row_str.is_empty() {
            col_str.push(ch.to_ascii_uppercase());
        } else if ch.is_ascii_digit() {
            row_str.push(ch);
        } else {
            return None;
        }
    }
    if col_str.is_empty() || row_str.is_empty() {
        return None;
    }
    let mut col = 0_usize;
    for b in col_str.bytes() {
        col = col * 26 + ((b - b'A') as usize + 1);
    }
    let row: usize = row_str.parse().ok()?;
    if row == 0 || col == 0 {
        return None;
    }
    Some((row - 1, col - 1))
}

fn collect_range_values(rows: &[Vec<String>], arg: &str, depth: usize) -> Result<Vec<f64>, String> {
    let mut vals = Vec::new();
    for part in arg.split(',') {
        let p = part.trim();
        if let Some((a, b)) = p.split_once(':') {
            if let (Some((r1, c1)), Some((r2, c2))) = (parse_cell_ref(a), parse_cell_ref(b)) {
                let (r_lo, r_hi) = (r1.min(r2), r1.max(r2));
                let (c_lo, c_hi) = (c1.min(c2), c1.max(c2));
                for r in r_lo..=r_hi {
                    for c in c_lo..=c_hi {
                        if let Some(v) = eval_cell_num(rows, r, c, depth)? {
                            vals.push(v);
                        }
                    }
                }
            }
        } else if let Some((r, c)) = parse_cell_ref(p) {
            if let Some(v) = eval_cell_num(rows, r, c, depth)? {
                vals.push(v);
            }
        } else if let Some(v) = parse_numeric(p) {
            vals.push(v);
        }
    }
    Ok(vals)
}

fn eval_func_call(rows: &[Vec<String>], expr: &str, depth: usize) -> Option<Result<f64, String>> {
    let s = expr.trim();
    if !s.ends_with(')') {
        return None;
    }
    let upper = s.to_ascii_uppercase();
    for func in ["SUM(", "AVERAGE(", "AVG(", "MIN(", "MAX(", "COUNT("] {
        if upper.starts_with(func) {
            // Verify the opening '(' matches the final ')'
            let mut paren = 0_i32;
            let mut wraps_entire = true;
            for (idx, ch) in s[func.len() - 1..].char_indices() {
                match ch {
                    '(' => paren += 1,
                    ')' => {
                        paren -= 1;
                        if paren == 0 && idx + func.len() < s.len() {
                            wraps_entire = false;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            if !wraps_entire || paren != 0 {
                continue;
            }
            let inner = &s[func.len()..s.len() - 1];
            let vals = match collect_range_values(rows, inner, depth) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            return Some(match func {
                "SUM(" => Ok(vals.iter().sum()),
                "AVERAGE(" | "AVG(" => {
                    if vals.is_empty() {
                        Ok(0.0)
                    } else {
                        Ok(vals.iter().sum::<f64>() / vals.len() as f64)
                    }
                }
                "MIN(" => Ok(if vals.is_empty() { 0.0 } else { vals.into_iter().fold(f64::INFINITY, f64::min) }),
                "MAX(" => Ok(if vals.is_empty() { 0.0 } else { vals.into_iter().fold(f64::NEG_INFINITY, f64::max) }),
                "COUNT(" => Ok(vals.len() as f64),
                _ => Err("#NAME?".into()),
            });
        }
    }
    None
}

fn eval_formula(rows: &[Vec<String>], expr: &str, depth: usize) -> Result<f64, String> {
    eval_arith(rows, expr, depth)
}

fn eval_arith(rows: &[Vec<String>], expr: &str, depth: usize) -> Result<f64, String> {
    let s = expr.trim();
    if s.is_empty() {
        return Ok(0.0);
    }
    // Split on top-level binary '+' or '-' (rightmost for left-associativity, skipping unary signs)
    let mut paren = 0_i32;
    for (i, ch) in s.char_indices().rev() {
        match ch {
            ')' => paren += 1,
            '(' => paren -= 1,
            '+' | '-' if paren == 0 && i > 0 => {
                let prev = s[..i].trim_end().chars().last();
                if matches!(prev, None | Some('+' | '-' | '*' | '/' | '(')) {
                    continue;
                }
                let lhs = eval_arith(rows, &s[..i], depth)?;
                let rhs = eval_arith(rows, &s[i + 1..], depth)?;
                return Ok(if ch == '+' { lhs + rhs } else { lhs - rhs });
            }
            _ => {}
        }
    }
    // Split on top-level '*' or '/'
    paren = 0;
    for (i, ch) in s.char_indices().rev() {
        match ch {
            ')' => paren += 1,
            '(' => paren -= 1,
            '*' | '/' if paren == 0 && i > 0 => {
                let lhs = eval_arith(rows, &s[..i], depth)?;
                let rhs = eval_arith(rows, &s[i + 1..], depth)?;
                if ch == '/' && rhs.abs() < 1e-12 {
                    return Err("#DIV/0!".into());
                }
                return Ok(if ch == '*' { lhs * rhs } else { lhs / rhs });
            }
            _ => {}
        }
    }
    if let Some(rest) = s.strip_prefix('-') {
        return Ok(-eval_arith(rows, rest, depth)?);
    }
    if let Some(rest) = s.strip_prefix('+') {
        return eval_arith(rows, rest, depth);
    }
    if let Some(res) = eval_func_call(rows, s, depth) {
        return res;
    }
    if s.starts_with('(') && s.ends_with(')') {
        return eval_arith(rows, &s[1..s.len() - 1], depth);
    }
    if let Some((r, c)) = parse_cell_ref(s) {
        return Ok(eval_cell_num(rows, r, c, depth)?.unwrap_or(0.0));
    }
    parse_numeric(s).ok_or_else(|| "#VALUE!".into())
}

fn parse_csv_line(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                if in_quotes && chars.peek() == Some(&'"') {
                    cur.push('"');
                    chars.next();
                } else {
                    in_quotes = !in_quotes;
                }
            }
            ',' if !in_quotes => {
                out.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    out.push(cur.trim().to_string());
    out
}

fn local_name(name: &[u8]) -> &[u8] {
    match name.iter().rposition(|&b| b == b':') {
        Some(pos) => &name[pos + 1..],
        None => name,
    }
}

fn attr_val(e: &quick_xml::events::BytesStart<'_>, target: &[u8]) -> Option<String> {
    for attr in e.attributes().flatten() {
        if local_name(attr.key.as_ref()) == target {
            if let Ok(v) = attr.unescape_value() {
                return Some(v.into_owned());
            }
        }
    }
    None
}

fn parse_shared_strings(xml: &str) -> Vec<String> {
    let mut reader = Reader::from_str(xml);
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_si = false;
    let mut in_t = false;
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => match local_name(e.name().as_ref()) {
                b"si" => {
                    in_si = true;
                    cur.clear();
                }
                b"t" if in_si => in_t = true,
                _ => {}
            },
            Ok(Event::Text(e)) if in_t => {
                if let Ok(t) = e.unescape() {
                    cur.push_str(&t);
                }
            }
            Ok(Event::End(ref e)) => match local_name(e.name().as_ref()) {
                b"t" => in_t = false,
                b"si" => {
                    out.push(cur.clone());
                    in_si = false;
                }
                _ => {}
            },
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    out
}

fn parse_sheet_xml(xml: &str, shared: &[String]) -> Result<Vec<Vec<String>>, String> {
    let mut reader = Reader::from_str(xml);
    let mut cells: Vec<(usize, usize, String)> = Vec::new();
    let mut cur_ref: Option<(usize, usize)> = None;
    let mut cur_type = String::new();
    let mut in_v = false;
    let mut in_f = false;
    let mut in_t = false;
    let mut val_text = String::new();
    let mut formula_text = String::new();
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => match local_name(e.name().as_ref()) {
                b"c" => {
                    cur_ref = attr_val(e, b"r").and_then(|r| parse_cell_ref(&r));
                    cur_type = attr_val(e, b"t").unwrap_or_default();
                    val_text.clear();
                    formula_text.clear();
                }
                b"v" if cur_ref.is_some() => in_v = true,
                b"f" if cur_ref.is_some() => in_f = true,
                b"t" if cur_ref.is_some() => in_t = true,
                _ => {}
            },
            Ok(Event::Text(e)) => {
                if let Ok(t) = e.unescape() {
                    if in_f {
                        formula_text.push_str(&t);
                    } else if in_v || in_t {
                        val_text.push_str(&t);
                    }
                }
            }
            Ok(Event::End(ref e)) => match local_name(e.name().as_ref()) {
                b"v" => in_v = false,
                b"f" => in_f = false,
                b"t" => in_t = false,
                b"c" => {
                    if let Some((r, c)) = cur_ref.take() {
                        let resolved = if !formula_text.is_empty() {
                            format!("={formula_text}")
                        } else if cur_type == "s" {
                            val_text
                                .trim()
                                .parse::<usize>()
                                .ok()
                                .and_then(|i| shared.get(i))
                                .cloned()
                                .unwrap_or_default()
                        } else {
                            val_text.clone()
                        };
                        cells.push((r, c, resolved));
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(err) => return Err(format!("XLSX parse error: {err}")),
            _ => {}
        }
        buf.clear();
    }

    let max_r = cells.iter().map(|(r, _, _)| *r).max().unwrap_or(0);
    let max_c = cells.iter().map(|(_, c, _)| *c).max().unwrap_or(0);
    let mut rows = vec![vec![String::new(); max_c + 1]; max_r + 1];
    for (r, c, v) in cells {
        rows[r][c] = v;
    }
    Ok(rows)
}

fn col_label(mut col: usize) -> String {
    let mut out = Vec::new();
    col += 1;
    while col > 0 {
        let rem = (col - 1) % 26;
        out.push((b'A' + rem as u8) as char);
        col = (col - 1) / 26;
    }
    out.into_iter().rev().collect()
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn render_sheet_xml(raw_rows: &[Vec<String>], eval_rows: &[Vec<String>]) -> String {
    let mut out = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <sheetData>
"#,
    );
    for (r_idx, row) in raw_rows.iter().enumerate() {
        out.push_str(&format!(r#"    <row r="{}">"#, r_idx + 1));
        for (c_idx, raw) in row.iter().enumerate() {
            if raw.is_empty() {
                continue;
            }
            let cell_ref = format!("{}{}", col_label(c_idx), r_idx + 1);
            if let Some(formula) = raw.trim().strip_prefix('=') {
                let val = eval_rows
                    .get(r_idx)
                    .and_then(|er| er.get(c_idx))
                    .map(|s| s.as_str())
                    .unwrap_or("0");
                out.push_str(&format!(
                    r#"<c r="{cell_ref}"><f>{}</f><v>{}</v></c>"#,
                    xml_escape(formula),
                    xml_escape(val)
                ));
            } else if raw.trim().parse::<f64>().is_ok() {
                out.push_str(&format!(r#"<c r="{cell_ref}"><v>{}</v></c>"#, xml_escape(raw.trim())));
            } else {
                out.push_str(&format!(
                    r#"<c r="{cell_ref}" t="inlineStr"><is><t>{}</t></is></c>"#,
                    xml_escape(raw)
                ));
            }
        }
        out.push_str("</row>\n");
    }
    out.push_str("  </sheetData>\n</worksheet>\n");
    out
}

fn parse_workbook_sheet_names(xml: &str) -> Vec<String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut names = Vec::new();
    let mut buf = Vec::new();
    while let Ok(ev) = reader.read_event_into(&mut buf) {
        match ev {
            Event::Start(e) | Event::Empty(e) if e.local_name().as_ref() == b"sheet" => {
                for a in e.attributes().flatten() {
                    if a.key.as_ref() == b"name" {
                        if let Ok(v) = a.unescape_value() {
                            names.push(v.to_string());
                        }
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    names
}

fn render_content_types(sheet_count: usize) -> String {
    let mut out = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
"#,
    );
    for i in 1..=sheet_count {
        out.push_str(&format!(
            "  <Override PartName=\"/xl/worksheets/sheet{i}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>\n"
        ));
    }
    out.push_str("</Types>\n");
    out
}

fn render_workbook_xml(sheets: &[GridSheet]) -> String {
    let mut out = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets>
"#,
    );
    for (i, s) in sheets.iter().enumerate() {
        out.push_str(&format!(
            "    <sheet name=\"{}\" sheetId=\"{}\" r:id=\"rId{}\"/>\n",
            xml_escape(&s.name),
            i + 1,
            i + 1
        ));
    }
    out.push_str("  </sheets>\n</workbook>\n");
    out
}

fn render_workbook_rels(sheet_count: usize) -> String {
    let mut out = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
"#,
    );
    for i in 1..=sheet_count {
        out.push_str(&format!(
            "  <Relationship Id=\"rId{i}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet{i}.xml\"/>\n"
        ));
    }
    out.push_str("</Relationships>\n");
    out
}

const XLSX_ROOT_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_formula_and_xlsx_roundtrip() {
        let doc = GridDocument::sample();
        let eval = doc.evaluate();
        assert_eq!(eval.evaluated[4][2], "4500"); // =SUM(C2:C4) = 1200 + 2400 + 900
        assert_eq!(eval.evaluated[5][2], "1500"); // =AVERAGE(C2:C4)

        let bytes = doc.to_xlsx_bytes().expect("write xlsx");
        let parsed = GridDocument::open_xlsx_bytes(&bytes, "Roundtrip.xlsx").expect("read xlsx");
        assert_eq!(parsed.sheets.len(), 2);
        assert_eq!(parsed.sheets[0].name, "Q4 Budget");
        assert_eq!(parsed.sheets[1].name, "Summary");
        let eval2 = parsed.evaluate();
        assert_eq!(eval2.rows[4][2], "=SUM(C2:C4)");
        assert_eq!(eval2.evaluated[4][2], "4500");
    }

    #[test]
    fn grid_nested_formulas_and_error_guards() {
        let doc = GridDocument::from_csv(
            "Edge.csv",
            "A,B\n10,20\n=SUM(A2:B2)+10,=AVERAGE(A2:B2)*2\n=10/0,=B5\n=A5,=(SUM(A2:B2)+10)/2\n",
        );
        let eval = doc.evaluate();
        assert_eq!(eval.evaluated[2][0], "40");
        assert_eq!(eval.evaluated[2][1], "30");
        assert_eq!(eval.evaluated[3][0], "#DIV/0!");
        assert_eq!(eval.evaluated[4][1], "20");
        // Verify unary minus and strict #DIV/0! + #CYCLE! propagation
        let doc2 = GridDocument::from_csv(
            "UnaryAndErr.csv",
            "A,B\n=10*-2,=10/-2\n=-5+3,=10/0\n=B3+5,\"=SUM(B3,10)\"\n=B5,=A5\n",
        );
        let eval2 = doc2.evaluate();
        assert_eq!(eval2.evaluated[1][0], "-20");
        assert_eq!(eval2.evaluated[1][1], "-5");
        assert_eq!(eval2.evaluated[2][0], "-2");
        assert_eq!(eval2.evaluated[2][1], "#DIV/0!");
        assert_eq!(eval2.evaluated[3][0], "#DIV/0!");
        assert_eq!(eval2.evaluated[3][1], "#DIV/0!");
        assert_eq!(eval2.evaluated[4][0], "#CYCLE!");
        assert_eq!(eval2.evaluated[4][1], "#CYCLE!");
    }

    #[test]
    fn grid_multisheet_switch_and_add() {
        let mut doc = GridDocument::sample();
        let idx = doc.add_sheet("Forecast");
        assert_eq!(idx, 2);
        assert_eq!(doc.sheets.len(), 3);
        doc.rows[0][0] = "Q1".into();
        doc.switch_sheet(0);
        assert_eq!(doc.rows[0][0], "Category");
        doc.switch_sheet(2);
        assert_eq!(doc.rows[0][0], "Q1");
    }

    #[test]
    fn grid_csv_and_arithmetic() {
        let doc = GridDocument::from_csv("Test.csv", "Item,Qty,Price,Total\nPen,3,10,=B2*C2");
        let eval = doc.evaluate();
        assert_eq!(eval.evaluated[1][3], "30");
    }
}
