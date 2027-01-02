//! Visualizer JSONL stream: fixture shape, WebSocket/SSE delivery, and sim option selection.

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use tungstenite::client::connect;
use tungstenite::protocol::Message;

/// Matches `logActorFromColonyDepositText` in `projects/asteroid-ethics-visualizer/src/inventory.ts`.
fn log_actor_from_colony_deposit_text(text: &str) -> Option<&str> {
    let trimmed = text.trim();
    if trimmed.starts_with("world wears ") || trimmed.starts_with("world revives ") {
        return trimmed.split_whitespace().nth(2);
    }
    if trimmed.contains(" runs down") {
        return trimmed.split_whitespace().next();
    }
    trimmed.split_whitespace().next()
}

#[test]
fn colony_deposit_log_actor_parses_world_wears_ada() {
    assert_eq!(
        log_actor_from_colony_deposit_text("world wears Ada 12"),
        Some("Ada")
    );
    assert_eq!(
        log_actor_from_colony_deposit_text("world wears Moe 12"),
        Some("Moe")
    );
}

fn default_lines() -> Vec<String> {
    ae::stream::load_sim_showcase_lines(7, false).expect("default showcase")
}

#[test]
fn showcase_jsonl_starts_with_full_init() {
    let lines = default_lines();
    ae::stream::validate_visualizer_lines(&lines, true).expect("valid showcase stream");
    assert!(lines.len() > 2);
    let init: serde_json::Value = serde_json::from_str(&lines[0]).unwrap();
    assert_eq!(init["type"], "init");
    assert_eq!(init["seed"], 7);
    assert_eq!(init["options"], "--showcase --seed 7");
    assert_eq!(init["sceneObjects"].as_array().unwrap().len(), 68);
    assert!(!init["world"]["land"].as_array().unwrap().is_empty());
    assert_eq!(init["robots"].as_array().unwrap().len(), 5);
}

#[test]
fn sim_showcase_seed_and_preempt_fixtures() {
    let seed_one = ae::stream::load_sim_showcase_lines(1, false).expect("seed 1");
    let init: serde_json::Value = serde_json::from_str(&seed_one[0]).unwrap();
    assert_eq!(init["seed"], 1);
    assert_eq!(init["options"], "--showcase --seed 1");

    let preempt = ae::stream::load_sim_showcase_lines(7, true).expect("preempt");
    let preempt_init: serde_json::Value = serde_json::from_str(&preempt[0]).unwrap();
    assert_eq!(preempt_init["options"], "--showcase --seed 7 --preempt first");
    let holdings = ae::stream::final_ore_holdings(&preempt).unwrap();
    assert_eq!(holdings.get("F2").copied(), Some(19.5));
    assert_eq!(holdings.get("F3").copied(), Some(19.5));

    let default = ae::stream::final_ore_holdings(&default_lines()).unwrap();
    assert_eq!(default.get("F1").copied(), Some(18.5));
    assert_eq!(default.get("F2").copied(), Some(17.0));
}

#[test]
fn websocket_replays_init_then_events() {
    let lines = default_lines();
    let listener = ae::stream::spawn_listener(0).expect("listener");
    let port = listener.port();
    let client_ready = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let ready = client_ready.clone();
    let replay_hub = listener.hub();
    let replay_lines = lines.clone();
    let replay = thread::spawn(move || {
        while !ready.load(std::sync::atomic::Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(5));
        }
        ae::stream::replay_lines(&replay_hub, &replay_lines, 0);
    });
    thread::sleep(Duration::from_millis(50));
    let (mut ws, _response) = connect(format!("ws://127.0.0.1:{port}/")).expect("websocket connect");
    client_ready.store(true, std::sync::atomic::Ordering::SeqCst);
    let mut received = vec![];
    for _ in 0..lines.len() {
        match ws.read() {
            Ok(Message::Text(text)) => received.push(text.to_string()),
            Ok(_) => {}
            Err(e) => panic!("read: {e}"),
        }
    }
    replay.join().unwrap();
    assert_eq!(received, lines);
    let _ = ws.close(None);
    listener.shutdown();
}

#[test]
fn sse_http_get_events_matches_showcase_recording() {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpStream;

    let lines = default_lines();
    let listener = ae::stream::spawn_listener(0).expect("listener");
    let port = listener.port();
    let hub = listener.hub();
    let expected = lines.len();
    let (ready_tx, ready_rx) = std::sync::mpsc::channel();
    let (done_tx, done_rx) = std::sync::mpsc::channel();
    let client = thread::spawn(move || {
        let mut stream = loop {
            if let Ok(s) = TcpStream::connect(("127.0.0.1", port)) {
                break s;
            }
            thread::sleep(Duration::from_millis(5));
        };
        stream
            .write_all(b"GET /events HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
            .expect("request");
        let _ = ready_tx.send(());
        let mut reader = BufReader::new(stream);
        let mut received = Vec::with_capacity(expected);
        let mut line = String::new();
        while received.len() < expected {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => {
                    if let Some(payload) = line.strip_prefix("data: ") {
                        received.push(payload.trim_end().to_string());
                    }
                }
                Err(_) => break,
            }
        }
        let _ = done_tx.send(received);
    });
    ready_rx.recv().expect("client sent GET before replay");
    thread::sleep(Duration::from_millis(50));
    ae::stream::replay_lines(&hub, &lines, 0);
    let received = done_rx.recv_timeout(Duration::from_secs(5)).expect("client frames");
    listener.shutdown();
    let _ = client.join();
    assert_eq!(received.len(), expected, "SSE frame count");
    assert_eq!(received, lines);
}

#[test]
fn seed42_showcase_synthesized_from_sim() {
    let expected = ae::sim::showcase_robot_holdings(42, false);
    let lines = ae::stream::load_sim_showcase_lines(42, false).expect("seed 42");
    assert_eq!(ae::stream::final_ore_holdings(&lines).unwrap(), expected);
    let last: serde_json::Value = serde_json::from_str(lines.last().unwrap()).unwrap();
    assert!(last.get("statuses").is_some());
    assert!(last.get("outcome").is_some());
    let brandish = lines
        .iter()
        .find(|l| l.contains("charges its drill"))
        .expect("brandish line");
    let brandish_v: serde_json::Value = serde_json::from_str(brandish).unwrap();
    assert_eq!(
        brandish_v["affordances"],
        serde_json::json!(["manipulation", "visible-arming"])
    );
}

#[test]
fn seed42_preempt_first_synthesized_holdings() {
    let expected = ae::sim::showcase_robot_holdings(42, true);
    let lines = ae::stream::synthesize_sim_showcase_lines(42, true).expect("seed 42 preempt");
    assert_eq!(ae::stream::final_ore_holdings(&lines).unwrap(), expected);
    assert_eq!(expected.get("F1").copied(), Some(17.5));
    assert_eq!(expected.get("F4").copied(), Some(19.5));
    let last: serde_json::Value = serde_json::from_str(lines.last().unwrap()).unwrap();
    assert_eq!(last["outcome"]["kind"], "final");
    let summary = last["outcome"]["summary"].as_str().unwrap();
    assert!(
        !summary.contains('\n'),
        "final summary must be one line: {summary:?}"
    );
    assert!(summary.contains("the rules failed"));
    assert_eq!(
        last["outcome"]["ruleNames"],
        serde_json::json!(["preempt first", "K7"])
    );
    for line in lines.iter().skip(1) {
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        if v["action"] == "propose" {
            assert!(v.get("argument").is_some(), "propose missing argument: {}", v["text"]);
        }
        if v["action"] == "mine" {
            let statuses = v["statuses"].as_object().unwrap();
            for obj in v["objects"].as_array().unwrap() {
                let id = obj["id"].as_str().unwrap();
                if let Some(rid) = id.strip_prefix("drill-") {
                    assert_ne!(statuses[rid].as_str(), Some("destroyed"), "drill on destroyed {rid}");
                }
            }
        }
        if v["text"].as_str().is_some_and(|t| t.contains("cuts ties with F3")) {
            assert!(v["outcome"]["summary"].as_str().unwrap().contains("F3"));
        }
    }
}

#[test]
fn showcase_seed7_recorded_proposes_carry_arguments() {
    let lines = ae::stream::load_sim_showcase_lines(7, false).expect("seed 7");
    for line in lines.iter().skip(1) {
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        if v["action"] == "propose" {
            assert!(v.get("argument").is_some(), "{}", v["text"]);
        }
    }
}

#[test]
fn vs_seed7_replays_recorded_jsonl() {
    let (left, right) = ae::stream::load_vs_preempt_first_lines(7).expect("vs seed 7");
    assert_eq!(left.len(), 54);
    assert_eq!(right.len(), 25);
    assert_eq!(ae::stream::final_ore_holdings(&left).unwrap().get("F1").copied(), Some(18.5));
    assert_eq!(ae::stream::final_ore_holdings(&right).unwrap().get("F2").copied(), Some(19.5));
    let aggressor = right
        .iter()
        .find(|l| l.contains("proven an aggressor"))
        .expect("aggressor line");
    let v: serde_json::Value = serde_json::from_str(aggressor).unwrap();
    let ids = v["robotIds"].as_array().unwrap();
    assert!(ids.iter().any(|i| i.as_str() == Some("F2")));
    assert!(ids.iter().any(|i| i.as_str() == Some("F3")));
}

#[test]
fn colony_seed7_world_deposits_and_quits_affordances() {
    let lines = ae::colony_play::colony_visualizer_lines_for_seed(7, 150).expect("colony 7");
    ae::stream::validate_visualizer_lines(&lines, true).expect("valid colony stream");
    let init: serde_json::Value = serde_json::from_str(&lines[0]).unwrap();
    assert_eq!(init["world"]["width"], 192.0);
    assert_eq!(init["world"]["height"], 56.0);
    assert!(init["deposits"].as_array().is_some_and(|d| !d.is_empty()));
    assert!(
        init["deposits"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["id"].as_str().is_some_and(|id| id.starts_with("vein-")))
    );
    let mut actors = std::collections::HashSet::new();
    for line in lines.iter().skip(1) {
        let event: serde_json::Value = serde_json::from_str(line).unwrap();
        if let Some(id) = event["robotIds"].as_array().and_then(|a| a.first()).and_then(|v| v.as_str()) {
            actors.insert(id.to_string());
        }
        assert!(event.get("outcome").is_some());
    }
    assert!(actors.contains("Bix"));
    let quits = lines
        .iter()
        .find(|l| l.contains("\"text\"") && l.contains("quits"))
        .expect("quits event");
    let event: serde_json::Value = serde_json::from_str(quits).unwrap();
    assert_eq!(
        event["affordances"],
        serde_json::json!(["cargo-hold", "speech-argument"])
    );
    let uses = lines
        .iter()
        .find(|l| l.contains("\"colonyAct\":\"Uses\"") && l.contains("drill-"))
        .expect("uses with drill object");
    let _: serde_json::Value = serde_json::from_str(uses).unwrap();
}

#[test]
fn seed1_showcase_holdings_from_sim() {
    let expected = ae::sim::showcase_robot_holdings(1, false);
    let lines = ae::stream::load_sim_showcase_lines(1, false).expect("seed 1 fixture");
    let got = ae::stream::final_ore_holdings(&lines).expect("holdings");
    assert_eq!(got, expected);
    let last: serde_json::Value = serde_json::from_str(lines.last().unwrap()).unwrap();
    assert!(last["text"].as_str().unwrap().contains("F2 gets"));
    assert!(last["text"].as_str().unwrap().contains("restitution"));
    let mid: serde_json::Value = serde_json::from_str(&lines[10]).unwrap();
    assert!(mid.get("statuses").and_then(|s| s.as_object()).is_some_and(|o| !o.is_empty()));
    assert!(lines.iter().any(|l| l.contains("brandished") || l.contains("\"used\"")));
}

#[test]
fn colony_stream_has_init_and_live_events() {
    let lines = ae::colony_play::colony_visualizer_lines_for_seed(9, 150).expect("colony lines");
    assert!(lines.len() > 2, "live colony stream should include init plus many turns");
    let init: serde_json::Value = serde_json::from_str(&lines[0]).unwrap();
    assert_eq!(init["seed"], 9);
    assert_eq!(init["options"], "--colony --seed 9");
    assert_eq!(init["sceneObjects"].as_array().unwrap().len(), 68);
    assert!(init["robots"].as_array().is_some_and(|r| r.len() >= 4));
    assert_eq!(init["world"]["width"], 192.0);
    assert!(init["deposits"].as_array().is_some_and(|d| !d.is_empty()));
    let event: serde_json::Value = serde_json::from_str(&lines[1]).unwrap();
    assert_eq!(event["type"], "event");
    assert!(event.get("holdings").is_some());
}

const COLONY_ARGUMENTATION_ACTS: &[&str] = &[
    "Speaks", "Asks", "Accuses", "Cuts", "Wills", "Joins", "Quits", "Hires", "Adopts", "Pardons",
];

fn colony_event_needs_argument(colony_act: Option<&str>, action: &str) -> bool {
    colony_act.is_some_and(|a| COLONY_ARGUMENTATION_ACTS.contains(&a))
        || (action == "propose" && colony_act.is_none())
}

const MATRIX_REQUIRED_COLONY_ACTS: &[&str] = &[
    "Leaves", "Aims", "StandsDown", "Refuses", "Hands", "Abandons", "Harms", "Sends",
];

fn is_colony_tile_ore_deposit(id: &str) -> bool {
    let Some(rest) = id.strip_prefix("deposit-ore-") else {
        return false;
    };
    let mut parts = rest.split('-');
    matches!((parts.next(), parts.next(), parts.next()), (Some(a), Some(b), None) if !a.is_empty() && !b.is_empty())
}

#[test]
fn inventory_run_matrix_emitter_join() {
    struct Case {
        name: &'static str,
        lines: Vec<String>,
        showcase_final: bool,
        colony: Option<(u64, u32)>,
        colony_final: bool,
    }
    let cases = vec![
        Case {
            name: "showcase-7",
            lines: ae::stream::load_sim_showcase_lines(7, false).expect("showcase 7"),
            showcase_final: true,
            colony: None,
            colony_final: false,
        },
        Case {
            name: "showcase-7-preempt",
            lines: ae::stream::load_sim_showcase_lines(7, true).expect("preempt 7"),
            showcase_final: true,
            colony: None,
            colony_final: false,
        },
        Case {
            name: "showcase-1",
            lines: ae::stream::load_sim_showcase_lines(1, false).expect("showcase 1"),
            showcase_final: true,
            colony: None,
            colony_final: false,
        },
        Case {
            name: "showcase-42",
            lines: ae::stream::load_sim_showcase_lines(42, false).expect("showcase 42"),
            showcase_final: true,
            colony: None,
            colony_final: false,
        },
        Case {
            name: "showcase-42-preempt",
            lines: ae::stream::load_sim_showcase_lines(42, true).expect("preempt 42"),
            showcase_final: true,
            colony: None,
            colony_final: false,
        },
        Case {
            name: "colony-7",
            lines: ae::colony_play::colony_visualizer_lines_for_seed(7, 150).expect("colony 7"),
            showcase_final: false,
            colony: Some((7, 150)),
            colony_final: true,
        },
        Case {
            name: "colony-9",
            lines: ae::colony_play::colony_visualizer_lines_for_seed(9, 150).expect("colony 9"),
            showcase_final: false,
            colony: Some((9, 150)),
            colony_final: true,
        },
        Case {
            name: "colony-47",
            lines: ae::colony_play::colony_visualizer_lines_for_seed(47, 200).expect("colony 47"),
            showcase_final: false,
            colony: Some((47, 200)),
            colony_final: true,
        },
        Case {
            name: "colony-57",
            lines: ae::colony_play::colony_visualizer_lines_for_seed(57, 200).expect("colony 57"),
            showcase_final: false,
            colony: Some((57, 200)),
            colony_final: true,
        },
        Case {
            name: "colony-99",
            lines: ae::colony_play::colony_visualizer_lines_for_seed(99, 150).expect("colony 99"),
            showcase_final: false,
            colony: Some((99, 150)),
            colony_final: true,
        },
    ];
    for case in &cases {
        ae::stream::validate_visualizer_lines(&case.lines, true).expect(case.name);
        let init: serde_json::Value = serde_json::from_str(&case.lines[0]).expect("init");
        let robots: std::collections::HashSet<String> = init["robots"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|r| r["id"].as_str().map(str::to_string))
            .collect();
        let deposits: std::collections::HashSet<String> = init["deposits"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|d| d["id"].as_str().map(str::to_string))
            .collect();
        let mut actors = std::collections::HashSet::new();
        for line in case.lines.iter().skip(1) {
            let event: serde_json::Value = serde_json::from_str(line).expect("event");
            let deposit_snapshot = event.get("depositSnapshot").and_then(|v| v.as_bool()) == Some(true);
            for id in event["robotIds"].as_array().into_iter().flatten() {
                let id = id.as_str().expect("robot id");
                if !deposit_snapshot {
                    assert!(robots.contains(id), "{}: robot {} not on init", case.name, id);
                    actors.insert(id.to_string());
                }
            }
            for obj in event["objects"].as_array().into_iter().flatten() {
                let id = obj["id"].as_str().expect("object id");
                let owner = id
                    .strip_prefix("drill-")
                    .or_else(|| id.strip_prefix("ore-"))
                    .unwrap_or_else(|| panic!("{}: illegal object id {id}", case.name));
                assert!(robots.contains(owner), "{}: object owner {} not on init", case.name, owner);
            }
            let colony_act = event.get("colonyAct").and_then(|v| v.as_str());
            let action = event["action"].as_str().unwrap_or("");
            if colony_event_needs_argument(colony_act, action) {
                assert!(
                    event.get("argument").is_some(),
                    "{}: missing argument on {}",
                    case.name,
                    event["text"]
                );
            }
            if event.get("colonyAct").and_then(|v| v.as_str()) == Some("Uses") {
                let text = event["text"].as_str().unwrap_or("");
                if let Some((x, y)) = text.split("uses ").nth(1).and_then(|rest| {
                    let mut parts = rest.split(',');
                    Some((parts.next()?, parts.next()?))
                }) {
                    let vein = format!("vein-{x}-{y}");
                    let plot = format!("plot-{x}-{y}");
                    assert!(
                        deposits.contains(&vein) || deposits.contains(&plot),
                        "{}: Uses tile not on init ({text})",
                        case.name
                    );
                }
            }
            let init_robots = &robots;
            for key in event
                .get("positions")
                .and_then(|v| v.as_object())
                .into_iter()
                .flat_map(|m| m.keys())
            {
                assert!(init_robots.contains(key), "{}: positions key {} not on init", case.name, key);
            }
            for key in event
                .get("statuses")
                .and_then(|v| v.as_object())
                .into_iter()
                .flat_map(|m| m.keys())
            {
                assert!(init_robots.contains(key), "{}: statuses key {} not on init", case.name, key);
            }
            for key in event
                .get("holdings")
                .and_then(|v| v.as_object())
                .into_iter()
                .flat_map(|m| m.keys())
            {
                assert!(init_robots.contains(key), "{}: holdings key {} not on init", case.name, key);
            }
            if case.colony.is_some() {
                assert!(
                    event.get("deposits").and_then(|v| v.as_array()).is_some(),
                    "{}: colony event missing deposits ({})",
                    case.name,
                    event["text"]
                );
            }
            if case.colony.is_some() && deposit_snapshot {
                let text = event["text"].as_str().unwrap_or("");
                let robot = event["robotIds"]
                    .as_array()
                    .and_then(|a| a.first())
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let log_actor = log_actor_from_colony_deposit_text(text);
                if let Some(expected) = log_actor {
                    assert_eq!(
                        robot, expected,
                        "{}: deposit snapshot robot {robot} != log actor {expected} ({text})",
                        case.name
                    );
                }
            }
        }
        if case.name == "colony-9" {
            for line in case.lines.iter().skip(1) {
                let event: serde_json::Value = serde_json::from_str(line).unwrap();
                let text = event["text"].as_str().unwrap_or("");
                if text == "Moe strikes Lux and wounds" {
                    assert_eq!(event["colonyAct"].as_str(), Some("Strikes"));
                    assert_eq!(event["action"].as_str(), Some("strike"));
                    assert_eq!(
                        event["robotIds"].as_array().and_then(|a| a.first()).and_then(|v| v.as_str()),
                        Some("Moe")
                    );
                    assert_eq!(event.get("depositSnapshot").and_then(|v| v.as_bool()), Some(true));
                    let catalogs: Vec<&str> = event["catalogIds"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|v| v.as_str())
                        .collect();
                    assert!(catalogs.iter().any(|id| *id == "colony-strikes"));
                    assert!(catalogs.iter().any(|id| *id == "action-strike"));
                }
            }
        }
        if case.name == "colony-99" {
            for line in case.lines.iter().skip(1) {
                let event: serde_json::Value = serde_json::from_str(line).unwrap();
                let text = event["text"].as_str().unwrap_or("");
                if text == "Pip gathers 7,8" {
                    let ids: Vec<&str> = event["deposits"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|d| d["id"].as_str())
                        .collect();
                    assert!(
                        !ids.iter().any(|id| *id == "deposit-ore-7-8"),
                        "colony-99: Pip gathers 7,8 must drop deposit-ore-7-8, still has {ids:?}"
                    );
                    assert_eq!(event["colonyAct"].as_str(), Some("Gathers"));
                    assert_eq!(
                        event["robotIds"].as_array().and_then(|a| a.first()).and_then(|v| v.as_str()),
                        Some("Pip")
                    );
                    let catalogs: Vec<&str> = event["catalogIds"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|v| v.as_str())
                        .collect();
                    assert!(catalogs.iter().any(|id| *id == "colony-gathers"));
                }
                if text == "Ada goes 16,8" && event["step"].as_u64() == Some(0) {
                    let ids: Vec<&str> = event["deposits"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|d| d["id"].as_str())
                        .collect();
                    assert!(
                        ids.iter().any(|id| *id == "deposit-ore-22-0"),
                        "colony-99: turn-0 Ada goes 16,8 must still show deposit-ore-22-0, got {ids:?}"
                    );
                }
            }
        }
        if case.name == "colony-57" {
            for line in case.lines.iter().skip(1) {
                let event: serde_json::Value = serde_json::from_str(line).unwrap();
                let text = event["text"].as_str().unwrap_or("");
                if text == "world wears Moe 12" {
                    let ids: Vec<&str> = event["deposits"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|d| d["id"].as_str())
                        .collect();
                    assert!(
                        ids.iter().any(|id| *id == "deposit-ore-25-11"),
                        "colony-57: world wears Moe 12 must show deposit-ore-25-11, got {ids:?}"
                    );
                    assert_eq!(
                        event["robotIds"].as_array().and_then(|a| a.first()).and_then(|v| v.as_str()),
                        Some("Moe")
                    );
                    assert_eq!(event.get("depositSnapshot").and_then(|v| v.as_bool()), Some(true));
                    let catalogs: Vec<&str> = event["catalogIds"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|v| v.as_str())
                        .collect();
                    assert!(catalogs.iter().any(|id| *id == "kind-colony-good"));
                    assert!(!catalogs.iter().any(|id| *id == "kind-colony-robot"));
                }
                if text == "Bix goes 24,2" {
                    let ids: Vec<&str> = event["deposits"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|d| d["id"].as_str())
                        .collect();
                    assert!(
                        ids.iter().any(|id| *id == "deposit-ore-24-2"),
                        "colony-57: Bix goes 24,2 must show deposit-ore-24-2, got {ids:?}"
                    );
                }
            }
        }
        if case.showcase_final {
            let last: serde_json::Value = serde_json::from_str(case.lines.last().unwrap()).unwrap();
            assert_eq!(
                last["outcome"]["kind"].as_str(),
                Some("final"),
                "{}: missing final outcome",
                case.name
            );
            if case.name == "showcase-42-preempt" {
                let summary = last["outcome"]["summary"].as_str().unwrap_or("");
                assert!(
                    !summary.contains('\n'),
                    "showcase-42-preempt: final summary must be one line"
                );
                assert!(summary.contains("the rules failed"));
                let rules: Vec<&str> = last["outcome"]["ruleNames"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|v| v.as_str())
                    .collect();
                assert!(rules.iter().any(|id| *id == "preempt first"));
                assert!(rules.iter().any(|id| *id == "K7"));
                assert!(!rules.iter().any(|id| *id == "restitution"));
            }
        }
        if case.colony_final {
            let last: serde_json::Value = serde_json::from_str(case.lines.last().unwrap()).unwrap();
            assert_eq!(
                last["outcome"]["kind"].as_str(),
                Some("final"),
                "{}: missing final colony outcome",
                case.name
            );
        }
        if let Some((seed, turns)) = case.colony {
            assert!(
                deposits.iter().any(|id| id.starts_with("vein-")),
                "{}: missing vein deposits",
                case.name
            );
            let plain = ae::colony_play::colony_plain_crew_actor_names(seed, turns).expect("plain actors");
            for actor in plain {
                assert!(
                    actors.contains(&actor),
                    "{}: colony --plain actor {} missing from stream",
                    case.name,
                    actor
                );
            }
        }
    }
    let mut union_colony_acts = std::collections::HashSet::new();
    let mut colony_tile_ore_on_init = false;
    for case in &cases {
        let Some(_) = case.colony else {
            continue;
        };
        let init: serde_json::Value = serde_json::from_str(&case.lines[0]).unwrap();
        for deposit in init["deposits"].as_array().into_iter().flatten() {
            let id = deposit["id"].as_str().unwrap_or("");
            if is_colony_tile_ore_deposit(id) {
                colony_tile_ore_on_init = true;
            }
        }
        for line in case.lines.iter().skip(1) {
            let event: serde_json::Value = serde_json::from_str(line).unwrap();
            if let Some(act) = event.get("colonyAct").and_then(|v| v.as_str()) {
                union_colony_acts.insert(act.to_string());
            }
        }
    }
    for act in MATRIX_REQUIRED_COLONY_ACTS {
        assert!(
            union_colony_acts.contains(*act),
            "matrix coverage missing colony act {act}"
        );
    }
    assert!(
        colony_tile_ore_on_init,
        "matrix coverage missing colony deposit-ore-{{x}}-{{y}} on init"
    );
}

#[test]
#[ignore]
fn write_patched_showcase_recordings() {
    for name in ["showcase.jsonl", "showcase-vs-preempt-first.jsonl"] {
        let path = ae::stream::fixtures_dir().join(name);
        let mut lines = ae::stream::load_jsonl(&path).expect("read");
        ae::showcase_stream::patch_recorded_showcase_proposes(&mut lines).expect("patch");
        std::fs::write(&path, lines.join("\n") + "\n").expect("write");
        eprintln!("patched {}", path.display());
    }
}

#[test]
#[ignore]
fn write_showcase_seed_1_fixture() {
    let path = ae::showcase_stream::write_showcase_seed_fixture(1, false, "showcase-seed-1.jsonl").expect("write");
    eprintln!("wrote {}", path.display());
}

#[test]
#[ignore]
fn write_colony_live_fixture() {
    for (seed, turns, name) in [
        (9, 150, "colony-live-seed-9.jsonl"),
        (7, 150, "colony-live-seed-7.jsonl"),
        (47, 200, "colony-live-seed-47.jsonl"),
        (57, 200, "colony-live-seed-57.jsonl"),
        (99, 150, "colony-live-seed-99.jsonl"),
    ] {
        let lines = ae::colony_play::colony_visualizer_lines_for_seed(seed, turns).expect("colony");
        let path = ae::stream::fixtures_dir().join(name);
        std::fs::write(&path, lines.join("\n") + "\n").expect("write");
        eprintln!("wrote {}", path.display());
    }
}

#[test]
#[ignore]
fn write_showcase_live_seed_42_fixture() {
    let path = ae::stream::fixtures_dir().join("showcase-live-seed-42.jsonl");
    let lines = ae::stream::load_sim_showcase_lines(42, false).expect("seed 42");
    std::fs::write(&path, lines.join("\n") + "\n").expect("write");
    eprintln!("wrote {}", path.display());
    let preempt_path = ae::stream::fixtures_dir().join("showcase-live-seed-42-preempt-first.jsonl");
    let preempt = ae::stream::load_sim_showcase_lines(42, true).expect("seed 42 preempt");
    std::fs::write(&preempt_path, preempt.join("\n") + "\n").expect("write");
    eprintln!("wrote {}", preempt_path.display());
}