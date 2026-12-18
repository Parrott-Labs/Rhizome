use ratatui::widgets::ListState;

pub fn non_empty(s: &str) -> Option<String> {
    let t = s.trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}

pub fn parse_hours_from_message(msg: &str) -> Option<f64> {
    msg.strip_prefix('+')
        .and_then(|s| s.split(' ').next())
        .and_then(|s| s.parse::<f64>().ok())
}

pub fn step_list(state: &mut ListState, len: usize, delta: i64) {
    if len == 0 {
        return;
    }
    let cur = state.selected().unwrap_or(0) as i64;
    let next = (cur + delta).clamp(0, len as i64 - 1) as usize;
    state.select(Some(next));
}

/// Display an ISO date ("YYYY-MM-DD", optionally with a time suffix) as "DD-MM-YYYY".
/// Anything that doesn't look like an ISO date is returned unchanged.
pub fn dmy(iso: &str) -> String {
    match (iso.get(0..4), iso.get(5..7), iso.get(8..10)) {
        (Some(y), Some(m), Some(d)) if iso.as_bytes()[4] == b'-' && iso.as_bytes()[7] == b'-' => {
            format!("{d}-{m}-{y}")
        }
        _ => iso.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::dmy;

    #[test]
    fn dmy_formats() {
        assert_eq!(dmy("2026-10-30"), "30-10-2026");
        assert_eq!(dmy("2026-10-30T12:00:00Z"), "30-10-2026");
        assert_eq!(dmy(""), "");
        assert_eq!(dmy("soon"), "soon");
    }
}
