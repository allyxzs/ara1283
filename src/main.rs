use ara1283::grafico::chart_svg;
use ara1283::json::parse_meetings;
use ara1283::nucleo::{automate, demo_meetings, summary_json, Summary};
use ara1283::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1283 — Assistente de Reuniões (demo, 2026-12-17)",
        "es" => "ARA 1283 — Asistente de Reuniones (demo, 2026-12-17)",
        _ => "ARA 1283 — Meeting Assistant (demo, 2026-12-17)",
    };
    println!("{}", title);
    for r in &s.reports {
        println!(
            "- {:<24} {} {:>2}p {:>3}min readiness {:>3} ({}) decisions {} actions {} questions {} -> {} min/yr automated",
            r.title, r.recurrence, r.participants, r.duration_min, r.readiness,
            r.readiness_level, r.decisions.len(), r.actions.len(), r.questions.len(),
            r.annual_saved_min
        );
        for a in &r.actions {
            println!(
                "    @{} {} [{}]{}",
                a.owner,
                a.task,
                if a.due.is_empty() {
                    "no due date"
                } else {
                    &a.due
                },
                if a.overdue { " OVERDUE" } else { "" }
            );
        }
    }
    println!(
        "{} meetings · {} decisions · {} actions ({} overdue, {} without due date) · {} open questions · mean readiness {:.1} · {} min/yr automated",
        s.count, s.total_decisions, s.total_actions, s.overdue_actions,
        s.actions_without_due, s.open_questions, s.mean_readiness, s.annual_saved_min
    );
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:12830").expect("bind 127.0.0.1:12830");
    println!("ARA 1283 Meeting Assistant at http://127.0.0.1:12830");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(
                &mut stream,
                "200 OK",
                "application/json",
                "{\"ok\":true,\"agente\":\"ara1283\",\"porta\":12830}",
            );
        } else if first.starts_with("GET /api/demo") {
            let s = automate(&demo_meetings()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/automate") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_meetings(body).and_then(|m| automate(&m)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", e),
                ),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(
                &mut stream,
                "404 Not Found",
                "application/json",
                "{\"error\":\"not found\"}",
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1283 1.0.0"),
        "demo" => show(&automate(&demo_meetings()).unwrap(), lang),
        "automate" | "automatizar" => {
            let path = args
                .get(1)
                .expect("usage: ara1283 automate exemplo/reunioes.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let meetings = parse_meetings(&raw).expect("parse meetings");
            show(&automate(&meetings).expect("automate"), lang);
        }
        "grafico" => {
            let out = args
                .get(1)
                .map(|s| s.as_str())
                .unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_meetings())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | automate <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
