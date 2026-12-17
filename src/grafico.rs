use crate::nucleo::{automate, Meeting};

/// Annual automated minutes per meeting, deterministic byte-for-byte.
pub fn chart_svg(meetings: &[Meeting]) -> String {
    let s = automate(meetings).expect("demo meetings are valid");
    let max = s
        .reports
        .iter()
        .map(|r| r.annual_saved_min)
        .max()
        .unwrap_or(1) as f64;
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 420\" role=\"img\" aria-label=\"Automated minutes per year by meeting\">\n");
    out.push_str("<rect width=\"880\" height=\"420\" fill=\"#0d1807\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"23\" font-weight=\"700\" fill=\"#f2fbe4\">ARA 1283 — Repetitive minutes automated / year</text>\n");
    for (i, r) in s.reports.iter().enumerate() {
        let y = 86 + i * 72;
        let w = r.annual_saved_min as f64 / max * 430.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#d9f99d\">{}</text>",
            y + 22, r.title
        ));
        out.push_str(&format!(
            "<rect x=\"290\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"9\" fill=\"#a3e635\"/>",
            y, w
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" font-weight=\"700\" fill=\"#ffffff\">{} min ({}x/yr)</text>\n",
            302.0 + w, y + 22, r.annual_saved_min, r.occurrences_year
        ));
    }
    out.push_str("</svg>\n");
    out
}
