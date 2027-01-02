//! Stdout JSON probes for `npm run inventory` (showcase holdings, colony plain actors, live fingerprints).

use ae::colony_play;
use ae::sim;
use ae::stream;
use serde_json::{json, Value};
use std::collections::BTreeSet;

fn fingerprint_lines(lines: &[String]) -> Result<Value, String> {
    let mut actions = BTreeSet::new();
    let mut colony_acts = BTreeSet::new();
    let mut object_ids = BTreeSet::new();
    let mut deposit_ids = BTreeSet::new();
    let mut robot_ids = BTreeSet::new();
    let mut catalog_ids = BTreeSet::new();

    for (i, line) in lines.iter().enumerate() {
        let value: Value = serde_json::from_str(line).map_err(|e| format!("line {i}: {e}"))?;
        if value.get("type").and_then(|t| t.as_str()) == Some("init") {
            for deposit in value["deposits"].as_array().into_iter().flatten() {
                if let Some(id) = deposit["id"].as_str() {
                    deposit_ids.insert(id.to_string());
                }
            }
            for robot in value["robots"].as_array().into_iter().flatten() {
                if let Some(id) = robot["id"].as_str() {
                    robot_ids.insert(id.to_string());
                }
            }
            for entry in value["sceneObjects"].as_array().into_iter().flatten() {
                if let Some(id) = entry["id"].as_str() {
                    catalog_ids.insert(id.to_string());
                }
            }
            continue;
        }
        if let Some(action) = value["action"].as_str() {
            actions.insert(action.to_string());
        }
        if let Some(act) = value.get("colonyAct").and_then(|v| v.as_str()) {
            colony_acts.insert(act.to_string());
        }
        for id in value["robotIds"].as_array().into_iter().flatten() {
            if let Some(s) = id.as_str() {
                robot_ids.insert(s.to_string());
            }
        }
        for object in value["objects"].as_array().into_iter().flatten() {
            if let Some(id) = object["id"].as_str() {
                object_ids.insert(id.to_string());
            }
        }
        for id in value["catalogIds"].as_array().into_iter().flatten() {
            if let Some(s) = id.as_str() {
                catalog_ids.insert(s.to_string());
            }
        }
        for deposit in value["deposits"].as_array().into_iter().flatten() {
            if let Some(id) = deposit["id"].as_str() {
                deposit_ids.insert(id.to_string());
            }
        }
    }

  Ok(json!({
        "lineCount": lines.len(),
        "actions": actions,
        "colonyActs": colony_acts,
        "objectIds": object_ids,
        "depositIds": deposit_ids,
        "robotIds": robot_ids,
        "catalogIds": catalog_ids,
    }))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = match args.get(1).map(|s| s.as_str()) {
        Some("showcase-holdings") => {
            let seed: u64 = args.get(2).and_then(|s| s.parse().ok()).expect("seed");
            let preempt = args.get(3).map(|s| s == "true").unwrap_or(false);
            let holdings = sim::showcase_robot_holdings(seed, preempt);
            json!({ "holdings": holdings })
        }
        Some("colony-plain-actors") => {
            let seed: u64 = args.get(2).and_then(|s| s.parse().ok()).expect("seed");
            let turns: u32 = args.get(3).and_then(|s| s.parse().ok()).expect("turns");
            let actors: Vec<_> = colony_play::colony_plain_crew_actor_names(seed, turns)
                .expect("colony plain actors")
                .into_iter()
                .collect();
            json!({ "actors": actors })
        }
        Some("fingerprint-showcase") => {
            let seed: u64 = args.get(2).and_then(|s| s.parse().ok()).expect("seed");
            let preempt = args.get(3).map(|s| s == "true").unwrap_or(false);
            let lines = stream::load_sim_showcase_lines(seed, preempt).expect("showcase lines");
            fingerprint_lines(&lines).expect("fingerprint")
        }
        Some("fingerprint-colony") => {
            let seed: u64 = args.get(2).and_then(|s| s.parse().ok()).expect("seed");
            let turns: u32 = args.get(3).and_then(|s| s.parse().ok()).expect("turns");
            let lines = colony_play::colony_visualizer_lines_for_seed(seed, turns).expect("colony lines");
            fingerprint_lines(&lines).expect("fingerprint")
        }
        Some("showcase-init") => {
            let seed: u64 = args.get(2).and_then(|s| s.parse().ok()).expect("seed");
            let preempt = args.get(3).map(|s| s == "true").unwrap_or(false);
            let lines = stream::load_sim_showcase_lines(seed, preempt).expect("showcase lines");
            let value: Value = serde_json::from_str(&lines[0]).expect("init");
            json!({ "seed": value["seed"], "options": value["options"] })
        }
        Some("colony-init") => {
            let seed: u64 = args.get(2).and_then(|s| s.parse().ok()).expect("seed");
            let turns: u32 = args.get(3).and_then(|s| s.parse().ok()).expect("turns");
            let lines = colony_play::colony_visualizer_lines_for_seed(seed, turns).expect("colony lines");
            let value: Value = serde_json::from_str(&lines[0]).expect("init");
            json!({ "seed": value["seed"], "options": value["options"] })
        }
        _ => json!({
            "error": "usage: showcase-holdings|colony-plain-actors|fingerprint-showcase|fingerprint-colony|showcase-init|colony-init"
        }),
    };
    println!("{}", serde_json::to_string(&out).unwrap());
}