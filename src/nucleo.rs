//! Core of ARA 1283 Meeting Assistant: turns raw meeting notes into
//! structured minutes — decisions, owned actions with due dates, open
//! questions and risks — plus a readiness score, a preparation checklist,
//! a follow-up draft and an honest estimate of repetitive minutes saved.

#[derive(Debug, Clone, PartialEq)]
pub struct Meeting {
    pub title: String,
    pub participants: u32,
    pub duration_min: u32,
    pub recurrence: String, // once|weekly|biweekly|monthly
    pub agenda: Vec<String>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Action {
    pub owner: String,
    pub task: String,
    pub due: String, // YYYY-MM-DD or "" when missing
    pub overdue: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub title: String,
    pub participants: u32,
    pub duration_min: u32,
    pub recurrence: String,
    pub readiness: u32,                // 0..100
    pub readiness_level: &'static str, // ready|almost|unprepared
    pub decisions: Vec<String>,
    pub actions: Vec<Action>,
    pub questions: Vec<String>,
    pub risks: Vec<String>,
    pub checklist: Vec<&'static str>,
    pub follow_up: String,
    pub minutes_saved: u32,
    pub occurrences_year: u32,
    pub annual_saved_min: u32,
    pub annual_person_hours: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub total_decisions: usize,
    pub total_actions: usize,
    pub actions_without_due: usize,
    pub overdue_actions: usize,
    pub open_questions: usize,
    pub mean_readiness: f64,
    pub minutes_saved: u32,
    pub annual_saved_min: u32,
    pub busiest: String,
    pub reports: Vec<Report>,
}

pub const REFERENCE_DATE: &str = "2026-12-17";

pub fn occurrences_year(recurrence: &str) -> Option<u32> {
    match recurrence {
        "once" => Some(1),
        "weekly" => Some(52),
        "biweekly" => Some(26),
        "monthly" => Some(12),
        _ => None,
    }
}

/// Readiness: agenda breadth (40), right-sized room (25),
/// sane duration (20), notes to automate from (15).
pub fn readiness(m: &Meeting) -> u32 {
    let agenda = match m.agenda.len() {
        0 => 0,
        1 => 18,
        2 => 30,
        _ => 40,
    };
    let room = match m.participants {
        2..=8 => 25,
        9..=12 => 15,
        1 => 8,
        _ => 5,
    };
    let duration = match m.duration_min {
        15..=60 => 20,
        61..=90 => 12,
        _ => 5,
    };
    let notes = if m.notes.is_empty() { 0 } else { 15 };
    agenda + room + duration + notes
}

pub fn readiness_level(score: u32) -> &'static str {
    if score >= 80 {
        "ready"
    } else if score >= 55 {
        "almost"
    } else {
        "unprepared"
    }
}

/// Repetitive minutes automated per occurrence: drafting minutes (12),
/// chasing each action (4), logging each decision (3), filing questions (2).
pub fn minutes_saved(decisions: usize, actions: usize, questions: usize) -> u32 {
    12 + 4 * actions as u32 + 3 * decisions as u32 + 2 * questions as u32
}

fn strip_prefix_ci<'a>(line: &'a str, prefixes: &[&str]) -> Option<&'a str> {
    let lower = line.to_lowercase();
    for p in prefixes {
        if lower.starts_with(p) {
            return Some(line[p.len()..].trim());
        }
    }
    None
}

/// Parse "ACTION: @ana ship the report by 2026-12-20" (due part optional).
pub fn parse_action(rest: &str) -> Action {
    let mut owner = "unassigned".to_string();
    let mut text = rest.trim();
    if let Some(stripped) = text.strip_prefix('@') {
        let end = stripped.find(char::is_whitespace).unwrap_or(stripped.len());
        owner = stripped[..end].to_string();
        text = stripped[end..].trim();
    }
    let mut due = String::new();
    let mut task = text.to_string();
    if let Some(pos) = text.to_lowercase().rfind(" by ") {
        let candidate = text[pos + 4..].trim();
        if is_date(candidate) {
            due = candidate.to_string();
            task = text[..pos].trim().to_string();
        }
    }
    let overdue = !due.is_empty() && due.as_str() < REFERENCE_DATE;
    Action {
        owner,
        task,
        due,
        overdue,
    }
}

pub fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    s.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && s.chars()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

/// Classify every note line: DECISION:/ACTION:/TODO:/RISK: prefixes
/// (EN/PT/ES spellings) and lines ending in '?' as open questions.
pub fn extract(notes: &[String]) -> (Vec<String>, Vec<Action>, Vec<String>, Vec<String>) {
    let (mut decisions, mut actions, mut questions, mut risks) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for raw in notes {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(r) = strip_prefix_ci(line, &["decision:", "decisão:", "decisao:", "decisión:"])
        {
            decisions.push(r.to_string());
        } else if let Some(r) =
            strip_prefix_ci(line, &["action:", "ação:", "acao:", "acción:", "todo:"])
        {
            actions.push(parse_action(r));
        } else if let Some(r) = strip_prefix_ci(line, &["risk:", "risco:", "riesgo:"]) {
            risks.push(r.to_string());
        } else if line.ends_with('?') {
            questions.push(line.to_string());
        }
    }
    (decisions, actions, questions, risks)
}

pub fn checklist_for(m: &Meeting, actions: &[Action]) -> Vec<&'static str> {
    let mut out = Vec::new();
    if m.agenda.is_empty() {
        out.push("write_agenda");
    }
    if m.participants > 12 {
        out.push("trim_invite_list");
    }
    if m.duration_min > 60 {
        out.push("shorten_duration");
    }
    if actions.iter().any(|a| a.owner == "unassigned") {
        out.push("assign_owners");
    }
    if actions.iter().any(|a| a.due.is_empty()) {
        out.push("set_due_dates");
    }
    if actions.iter().any(|a| a.overdue) {
        out.push("chase_overdue");
    }
    out.push("send_minutes");
    out.push("schedule_follow_up");
    out
}

fn follow_up_draft(
    title: &str,
    decisions: &[String],
    actions: &[Action],
    questions: &[String],
) -> String {
    let mut s = format!("Subject: {} — minutes and next steps\n", title);
    s.push_str(&format!(
        "Decisions ({}): {}\n",
        decisions.len(),
        decisions.join("; ")
    ));
    let acts: Vec<String> = actions
        .iter()
        .map(|a| {
            if a.due.is_empty() {
                format!("@{} {}", a.owner, a.task)
            } else {
                format!("@{} {} (by {})", a.owner, a.task, a.due)
            }
        })
        .collect();
    s.push_str(&format!(
        "Actions ({}): {}\n",
        actions.len(),
        acts.join("; ")
    ));
    s.push_str(&format!(
        "Open questions ({}): {}",
        questions.len(),
        questions.join("; ")
    ));
    s
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn automate(meetings: &[Meeting]) -> Result<Summary, String> {
    if meetings.is_empty() {
        return Err("no meetings".into());
    }
    let mut reports = Vec::new();
    for m in meetings {
        if m.title.trim().is_empty() {
            return Err("meeting without title".into());
        }
        if m.participants == 0 || m.duration_min == 0 {
            return Err(format!("participants/duration must be > 0 in {}", m.title));
        }
        let occ = occurrences_year(&m.recurrence)
            .ok_or_else(|| format!("unknown recurrence '{}' in {}", m.recurrence, m.title))?;
        let (decisions, actions, questions, risks) = extract(&m.notes);
        let score = readiness(m);
        let saved = minutes_saved(decisions.len(), actions.len(), questions.len());
        reports.push(Report {
            title: m.title.clone(),
            participants: m.participants,
            duration_min: m.duration_min,
            recurrence: m.recurrence.clone(),
            readiness: score,
            readiness_level: readiness_level(score),
            checklist: checklist_for(m, &actions),
            follow_up: follow_up_draft(&m.title, &decisions, &actions, &questions),
            minutes_saved: saved,
            occurrences_year: occ,
            annual_saved_min: saved * occ,
            annual_person_hours: round2(
                m.participants as f64 * m.duration_min as f64 * occ as f64 / 60.0,
            ),
            decisions,
            actions,
            questions,
            risks,
        });
    }
    reports.sort_by(|a, b| b.annual_saved_min.cmp(&a.annual_saved_min));
    let mean =
        round2(reports.iter().map(|r| r.readiness as f64).sum::<f64>() / reports.len() as f64);
    Ok(Summary {
        count: reports.len(),
        total_decisions: reports.iter().map(|r| r.decisions.len()).sum(),
        total_actions: reports.iter().map(|r| r.actions.len()).sum(),
        actions_without_due: reports
            .iter()
            .flat_map(|r| &r.actions)
            .filter(|a| a.due.is_empty())
            .count(),
        overdue_actions: reports
            .iter()
            .flat_map(|r| &r.actions)
            .filter(|a| a.overdue)
            .count(),
        open_questions: reports.iter().map(|r| r.questions.len()).sum(),
        mean_readiness: mean,
        minutes_saved: reports.iter().map(|r| r.minutes_saved).sum(),
        annual_saved_min: reports.iter().map(|r| r.annual_saved_min).sum(),
        busiest: reports[0].title.clone(),
        reports,
    })
}

pub fn demo_meetings() -> Vec<Meeting> {
    vec![
        Meeting {
            title: "Weekly product sync".into(),
            participants: 6,
            duration_min: 45,
            recurrence: "weekly".into(),
            agenda: vec!["Roadmap".into(), "Metrics".into(), "Blockers".into()],
            notes: vec![
                "DECISION: ship onboarding v2 next Tuesday".into(),
                "ACTION: @ana prepare release notes by 2026-12-19".into(),
                "ACTION: @bruno review pricing page by 2026-12-15".into(),
                "ACTION: update the roadmap doc".into(),
                "RISK: payment provider sandbox is unstable".into(),
                "Who owns the beta invite list?".into(),
            ],
        },
        Meeting {
            title: "Design critique".into(),
            participants: 14,
            duration_min: 90,
            recurrence: "biweekly".into(),
            agenda: vec!["Portfolio review".into()],
            notes: vec![
                "DECISION: adopt the lime accent for dashboards".into(),
                "ACTION: @carla export icon set by 2026-12-22".into(),
                "Can we test with five users before Friday?".into(),
            ],
        },
        Meeting {
            title: "Monthly budget review".into(),
            participants: 4,
            duration_min: 60,
            recurrence: "monthly".into(),
            agenda: vec!["Spend".into(), "Forecast".into(), "Hiring".into()],
            notes: vec![
                "DECISION: freeze contractor budget until January".into(),
                "DECISION: move reporting to the 5th".into(),
                "ACTION: @diego send forecast sheet by 2026-12-18".into(),
            ],
        },
        Meeting {
            title: "Ad-hoc incident call".into(),
            participants: 9,
            duration_min: 30,
            recurrence: "once".into(),
            agenda: vec![],
            notes: vec![
                "ACTION: @elena publish postmortem by 2026-12-20".into(),
                "RISK: same failure mode on the backup region".into(),
                "Do we page the vendor tonight?".into(),
            ],
        },
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let esc = crate::json::escape;
    let str_list = |v: &[String]| {
        v.iter()
            .map(|x| format!("\"{}\"", esc(x)))
            .collect::<Vec<_>>()
            .join(",")
    };
    let items: Vec<String> = s
        .reports
        .iter()
        .map(|r| {
            let acts: Vec<String> = r
                .actions
                .iter()
                .map(|a| {
                    format!(
                        "{{\"owner\":\"{}\",\"task\":\"{}\",\"due\":\"{}\",\"overdue\":{}}}",
                        esc(&a.owner), esc(&a.task), a.due, a.overdue
                    )
                })
                .collect();
            let checks: Vec<String> = r.checklist.iter().map(|c| format!("\"{}\"", c)).collect();
            format!(
                "{{\"title\":\"{}\",\"participants\":{},\"duration_min\":{},\"recurrence\":\"{}\",\"readiness\":{},\"readiness_level\":\"{}\",\"decisions\":[{}],\"actions\":[{}],\"questions\":[{}],\"risks\":[{}],\"checklist\":[{}],\"follow_up\":\"{}\",\"minutes_saved\":{},\"occurrences_year\":{},\"annual_saved_min\":{},\"annual_person_hours\":{}}}",
                esc(&r.title), r.participants, r.duration_min, r.recurrence, r.readiness,
                r.readiness_level, str_list(&r.decisions), acts.join(","), str_list(&r.questions),
                str_list(&r.risks), checks.join(","), esc(&r.follow_up), r.minutes_saved,
                r.occurrences_year, r.annual_saved_min, r.annual_person_hours
            )
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1283\",\"date\":\"{}\",\"count\":{},\"total_decisions\":{},\"total_actions\":{},\"actions_without_due\":{},\"overdue_actions\":{},\"open_questions\":{},\"mean_readiness\":{},\"minutes_saved\":{},\"annual_saved_min\":{},\"busiest\":\"{}\",\"reports\":[{}]}}",
        REFERENCE_DATE, s.count, s.total_decisions, s.total_actions, s.actions_without_due,
        s.overdue_actions, s.open_questions, s.mean_readiness, s.minutes_saved,
        s.annual_saved_min, esc(&s.busiest), items.join(",")
    )
}
