use ara1283::grafico::chart_svg;
use ara1283::json::parse_meetings;
use ara1283::nucleo::{
    automate, demo_meetings, extract, minutes_saved, occurrences_year, parse_action, readiness,
    summary_json, Meeting,
};
use ara1283::web::PAGE;

#[test]
fn demo_automation() {
    let s = automate(&demo_meetings()).unwrap();
    assert_eq!(s.count, 4);
    assert_eq!(s.total_decisions, 4);
    assert_eq!(s.total_actions, 6);
    assert_eq!(s.overdue_actions, 1); // bruno, due 2026-12-15 < 2026-12-17
    assert_eq!(s.actions_without_due, 1);
    assert_eq!(s.open_questions, 3);
    assert_eq!(s.busiest, "Weekly product sync");
    // weekly: 12 + 4*3 + 3*1 + 2*1 = 29 min x 52
    assert_eq!(s.reports[0].minutes_saved, 29);
    assert_eq!(s.reports[0].annual_saved_min, 29 * 52);
    assert!(s.reports[0].follow_up.contains("@ana"));
    assert!(s.reports[0].checklist.contains(&"chase_overdue"));
}

#[test]
fn extraction_prefixes_and_questions() {
    let notes: Vec<String> = [
        "DECISION: go",
        "decisão: ficar",
        "ACTION: @ana ship it by 2026-12-20",
        "TODO: tidy the board",
        "RISK: vendor delay",
        "Who approves?",
        "plain chatter",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let (d, a, q, r) = extract(&notes);
    assert_eq!(d.len(), 2);
    assert_eq!(a.len(), 2);
    assert_eq!(a[0].owner, "ana");
    assert_eq!(a[0].due, "2026-12-20");
    assert!(!a[0].overdue);
    assert_eq!(a[1].owner, "unassigned");
    assert_eq!(q.len(), 1);
    assert_eq!(r.len(), 1);
}

#[test]
fn action_parsing_edges() {
    let a = parse_action("@bruno review page by 2026-12-15");
    assert!(a.overdue);
    assert_eq!(a.task, "review page");
    let b = parse_action("update doc by Friday"); // not a date
    assert!(b.due.is_empty());
    assert_eq!(b.task, "update doc by Friday");
}

#[test]
fn readiness_and_recurrence() {
    assert_eq!(occurrences_year("weekly"), Some(52));
    assert_eq!(occurrences_year("daily"), None);
    let good = Meeting {
        title: "x".into(),
        participants: 5,
        duration_min: 30,
        recurrence: "weekly".into(),
        agenda: vec!["a".into(), "b".into(), "c".into()],
        notes: vec!["DECISION: go".into()],
    };
    assert_eq!(readiness(&good), 100);
    let bad = Meeting {
        agenda: vec![],
        participants: 20,
        duration_min: 120,
        notes: vec![],
        ..good
    };
    assert!(readiness(&bad) < 55);
    assert_eq!(minutes_saved(1, 3, 1), 29);
}

#[test]
fn errors() {
    assert!(automate(&[]).is_err());
    let mut m = demo_meetings();
    m[0].recurrence = "daily".into();
    assert!(automate(&m).is_err());
    assert!(parse_meetings("{}").is_err());
    assert!(parse_meetings("not json").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/reunioes.json").unwrap();
    let meetings = parse_meetings(&raw).unwrap();
    assert_eq!(meetings.len(), 4);
    assert_eq!(meetings[0].agenda.len(), 3);
    assert_eq!(meetings[0].notes.len(), 6);
    let s = automate(&meetings).unwrap();
    assert!(summary_json(&s).contains("\"busiest\":\"Weekly product sync\""));
    // bare array also parses
    assert_eq!(
        parse_meetings("[{\"title\":\"x\",\"participants\":2,\"duration_min\":30}]")
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_meetings()), chart_svg(&demo_meetings()));
    assert!(chart_svg(&demo_meetings()).contains("Weekly product sync"));
}

#[test]
fn trilingual_page() {
    for needle in [
        "en:{",
        "pt:{",
        "es:{",
        "localStorage",
        "ara1283-lang",
        "data-lang=\"en\"",
        "data-lang=\"pt\"",
        "data-lang=\"es\"",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    for key in [
        "subtitle", "step1t", "pipeline", "board", "minutes", "run", "limits", "followup", "peryear",
    ] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
