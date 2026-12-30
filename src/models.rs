use serde::{Deserialize, Serialize};
use std::fmt;

// ── ProjectStatus ─────────────────────────────────────────────────────────────

#[derive(Debug, Default, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProjectStatus {
    Lead,
    #[default]
    Pending,
    Active,
    Running,
    Blocked,
    Archived,
}

impl ProjectStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Lead => "lead",
            Self::Pending => "pending",
            Self::Active => "active",
            Self::Running => "running",
            Self::Blocked => "blocked",
            Self::Archived => "archived",
        }
    }

    pub fn color(self) -> ratatui::style::Color {
        crate::theme::status_color(self.as_str())
    }
}

impl fmt::Display for ProjectStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str()) // pad, not write_str, so `{:<10}` widths apply
    }
}

impl From<&str> for ProjectStatus {
    fn from(s: &str) -> Self {
        match s {
            "lead" => Self::Lead,
            "active" => Self::Active,
            "running" => Self::Running,
            "blocked" => Self::Blocked,
            "archived" => Self::Archived,
            _ => Self::Pending,
        }
    }
}

// ── BrokenProject ────────────────────────────────────────────────────────────

/// A project TOML file that failed to deserialize (e.g. unknown status string).
/// We keep enough info to display a warning and let the user repair it.
#[derive(Debug, Clone)]
pub struct BrokenProject {
    pub path: std::path::PathBuf,
    pub name: String,
    pub bad_status: String,
    pub raw_toml: String,
}

pub const PROJECT_STATUSES: &[ProjectStatus] = &[
    ProjectStatus::Lead,
    ProjectStatus::Pending,
    ProjectStatus::Active,
    ProjectStatus::Running,
    ProjectStatus::Blocked,
    ProjectStatus::Archived,
];

// ── Client ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Client {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub domain: Option<String>,
    #[serde(default)]
    pub city: Option<String>,
    #[serde(default)]
    pub country: Option<String>,
    #[serde(default)]
    pub primary_contact: Option<String>,
    #[serde(default)]
    pub primary_role: Option<String>,
    #[serde(default = "default_currency")]
    pub currency: String,
    #[serde(default)]
    pub default_rate_cents: Option<i64>,
    #[serde(default = "default_active")]
    pub status: String,
    #[serde(default)]
    pub acct_code: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

fn default_currency() -> String {
    "EUR".into()
}
fn default_active() -> String {
    "active".into()
}

impl Client {
    pub fn location_str(&self) -> String {
        match (&self.city, &self.country) {
            (Some(c), Some(co)) => format!("{} · {}", c, co),
            (Some(c), None) => c.clone(),
            (None, Some(co)) => co.clone(),
            _ => String::new(),
        }
    }
    pub fn rate_display(&self) -> String {
        self.default_rate_cents
            .map(|c| format!("€ {} / h", c / 100))
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub client_id: String,
    pub name: String,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub status: ProjectStatus,
    #[serde(default)]
    pub budget_hours: Option<f64>,
    #[serde(default = "default_budget_kind")]
    pub budget_kind: String, // "total" | "monthly"
    #[serde(default)]
    pub spent_hours: f64,
    #[serde(default)]
    pub rate_cents: Option<i64>,
    #[serde(default)]
    pub deadline: Option<String>,
    #[serde(default)]
    pub owner: Option<String>,
    #[serde(default)]
    pub repo_url: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub milestones: Vec<Milestone>,
    #[serde(default)]
    pub pulse: Vec<u8>, // 8 values 0–8 for sparkline
    // runtime only (not persisted)
    #[serde(skip)]
    pub client_name: Option<String>,
}

fn default_budget_kind() -> String {
    "total".into()
}

impl Project {
    pub fn status_color(&self) -> ratatui::style::Color {
        self.status.color()
    }
    pub fn is_monthly(&self) -> bool {
        self.budget_kind == "monthly"
    }
    /// Hours that count against the budget: this month's for a monthly budget, else all of them.
    pub fn budget_spent(&self, activity: &[ActivityEntry], today: chrono::NaiveDate) -> f64 {
        if !self.is_monthly() {
            return self.spent_hours;
        }
        let this_month = today.format("%Y-%m").to_string();
        activity
            .iter()
            .filter(|a| {
                a.kind == "hours"
                    && a.project_id.as_ref() == Some(&self.id)
                    && a.at.starts_with(&this_month)
            })
            .filter_map(|a| a.hours)
            .sum()
    }
    pub fn spent_pct(&self, activity: &[ActivityEntry], today: chrono::NaiveDate) -> Option<f64> {
        self.budget_hours
            .filter(|&b| b > 0.0)
            .map(|b| self.budget_spent(activity, today) / b)
    }
    pub fn deadline_display(&self) -> String {
        use chrono::{Local, NaiveDate};
        match &self.deadline {
            None => String::new(),
            Some(d) => {
                let today = Local::now().date_naive();
                if let Ok(due) = NaiveDate::parse_from_str(d, "%Y-%m-%d") {
                    let days = (due - today).num_days();
                    if days < 0 {
                        format!("{} · {}d ago", crate::utils::dmy(d), -days)
                    } else {
                        format!("{} · {}d", crate::utils::dmy(d), days)
                    }
                } else {
                    d.clone()
                }
            }
        }
    }
    pub fn sparkline_str(&self) -> String {
        const SPARKS: [char; 9] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
        let data: Vec<u8> = if self.pulse.is_empty() {
            vec![0; 8]
        } else {
            let mut p = self.pulse.clone();
            p.resize(8, 0);
            p
        };
        data.iter().map(|&v| SPARKS[v.min(8) as usize]).collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Milestone {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub done_at: Option<String>,
    #[serde(default)]
    pub due_at: Option<String>,
    pub ord: i64,
}

impl Milestone {
    pub fn is_done(&self) -> bool {
        self.done_at.is_some()
    }
    pub fn symbol(&self) -> &str {
        if self.is_done() { "✓" } else { "·" }
    }
    pub fn symbol_color(&self) -> ratatui::style::Color {
        if self.is_done() {
            crate::theme::GREEN
        } else {
            crate::theme::SUBTLE
        }
    }
    pub fn due_display(&self) -> String {
        crate::utils::dmy(self.due_at.as_deref().unwrap_or(""))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityEntry {
    pub id: String,
    #[serde(default)]
    pub client_id: Option<String>,
    #[serde(default)]
    pub project_id: Option<String>,
    pub kind: String,
    pub message: String,
    pub at: String,
    #[serde(default)]
    pub hours: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactMoment {
    pub id: String,
    pub client_id: String,
    pub kind: String, // email | phone | meeting
    pub summary: String,
    pub date: String, // YYYY-MM-DD
    pub created_at: String,
}

impl ContactMoment {
    pub fn kind_symbol(&self) -> &str {
        match self.kind.as_str() {
            "phone" => "☎",
            "meeting" => "◈",
            _ => "✉",
        }
    }
    pub fn kind_color(&self) -> ratatui::style::Color {
        match self.kind.as_str() {
            "phone" => crate::theme::GREEN,
            "meeting" => crate::theme::AMBER,
            _ => crate::theme::CYAN,
        }
    }
}

pub const CONTACT_KINDS: &[&str] = &["email", "phone", "meeting"];

// ── Kanban ────────────────────────────────────────────────────────────────────

#[derive(Debug, Default, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lane {
    #[default]
    Inbox,
    Todo,
    Doing,
    Waiting,
    Done,
}

pub const LANES: &[Lane] = &[
    Lane::Inbox,
    Lane::Todo,
    Lane::Doing,
    Lane::Waiting,
    Lane::Done,
];

impl Lane {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Inbox => "inbox",
            Self::Todo => "todo",
            Self::Doing => "doing",
            Self::Waiting => "waiting",
            Self::Done => "done",
        }
    }
}

/// Closed cards stay on the board this many days, then drop off the Done lane.
pub const DONE_VISIBLE_DAYS: i64 = 14;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Card {
    pub id: String,
    pub client_id: String,
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub lane: Lane,
    #[serde(default)]
    pub due: Option<String>, // YYYY-MM-DD
    pub created_at: String,
    #[serde(default)]
    pub closed_at: Option<String>,
}

impl Card {
    /// Open card whose due date is today or earlier.
    pub fn is_due(&self, today: chrono::NaiveDate) -> bool {
        self.closed_at.is_none()
            && self
                .due
                .as_deref()
                .and_then(|d| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
                .is_some_and(|d| d <= today)
    }

    /// Done cards only show while closed within `DONE_VISIBLE_DAYS`.
    pub fn on_board(&self, today: chrono::NaiveDate) -> bool {
        if self.lane != Lane::Done {
            return true;
        }
        self.closed_at
            .as_deref()
            .and_then(|c| c.get(..10))
            .and_then(|d| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
            .is_some_and(|d| (today - d).num_days() <= DONE_VISIBLE_DAYS)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Stats {
    pub total_clients: usize,
    pub active_projects: usize,
    pub total_projects: usize,
    pub attention_projects: usize,
    pub hours_this_week: f64,
    pub clients_this_quarter: usize,
}

/// Running timer, persisted so it survives quitting the TUI.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Timer {
    #[serde(default)]
    pub project_id: Option<String>,
    #[serde(default)]
    pub started_at: Option<String>,
    #[serde(default)]
    pub last_project_id: Option<String>,
}

impl Timer {
    pub fn running(&self) -> Option<&str> {
        self.started_at.as_ref().and(self.project_id.as_deref())
    }
    pub fn elapsed_secs(&self, now: chrono::DateTime<chrono::Utc>) -> Option<i64> {
        let start = chrono::DateTime::parse_from_rfc3339(self.started_at.as_deref()?).ok()?;
        let secs = (now - start.with_timezone(&chrono::Utc)).num_seconds();
        (secs >= 0).then_some(secs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn timer_elapsed() {
        let mut t = Timer {
            project_id: Some("p".into()),
            started_at: Some("2026-12-16T09:00:00Z".into()),
            last_project_id: None,
        };
        let now = chrono::DateTime::parse_from_rfc3339("2026-12-16T10:45:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc);
        assert_eq!(t.running(), Some("p"));
        assert_eq!(t.elapsed_secs(now), Some(6300));
        t.started_at = Some("2026-12-16T11:00:00Z".into()); // clock jumped back
        assert_eq!(t.elapsed_secs(now), None);
        t.started_at = None;
        assert_eq!(t.running(), None);
    }

    fn card(lane: Lane, due: Option<&str>, closed: Option<&str>) -> Card {
        Card {
            id: "x".into(),
            client_id: "c".into(),
            title: "t".into(),
            description: None,
            lane,
            due: due.map(Into::into),
            created_at: "2026-01-01T00:00:00Z".into(),
            closed_at: closed.map(Into::into),
        }
    }

    #[test]
    fn done_lane_window_and_due() {
        let today = NaiveDate::from_ymd_opt(2026, 11, 6).unwrap();
        assert!(card(Lane::Done, None, Some("2026-10-23T09:00:00Z")).on_board(today)); // 14 days
        assert!(!card(Lane::Done, None, Some("2026-10-22T09:00:00Z")).on_board(today)); // 15 days
        assert!(!card(Lane::Done, None, None).on_board(today));
        assert!(card(Lane::Todo, None, Some("2020-01-01T00:00:00Z")).on_board(today));

        assert!(card(Lane::Todo, Some("2026-11-06"), None).is_due(today));
        assert!(!card(Lane::Todo, Some("2026-11-07"), None).is_due(today));
        assert!(!card(Lane::Done, Some("2026-11-01"), Some("2026-11-02T00:00:00Z")).is_due(today));
    }

    #[test]
    fn monthly_budget_counts_this_month_only() {
        let entry = |project: &str, at: &str| ActivityEntry {
            id: "a".into(),
            client_id: None,
            project_id: Some(project.into()),
            kind: "hours".into(),
            message: String::new(),
            at: at.into(),
            hours: Some(5.0),
        };
        let activity = [
            entry("p", "2026-11-01T00:00:00Z"),
            entry("p", "2026-11-30T23:59:59Z"),
            entry("p", "2026-10-31T23:59:59Z"), // last month
            entry("p", "2025-11-15T09:00:00Z"), // same month, last year
            entry("other", "2026-11-10T09:00:00Z"),
        ];
        let mut p: Project = toml::from_str(
            "id = 'p'\nclient_id = 'c'\nname = 'n'\nbudget_hours = 20.0\n\
             budget_kind = 'monthly'\nspent_hours = 30.0\ncreated_at = ''\nupdated_at = ''",
        )
        .unwrap();
        let day = |m, d| NaiveDate::from_ymd_opt(2026, m, d).unwrap();
        assert_eq!(p.spent_pct(&activity, day(11, 6)), Some(0.5));
        assert_eq!(p.spent_pct(&activity, day(12, 1)), Some(0.0)); // new month starts at 0
        p.budget_kind = "total".into();
        assert_eq!(p.spent_pct(&activity, day(11, 6)), Some(1.5));
    }
}
