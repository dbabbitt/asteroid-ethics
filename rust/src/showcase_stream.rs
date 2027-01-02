//! Play-through showcase JSONL synthesis for the visualizer (`statuses`, objects, arguments).

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use serde_json::{json, Value};

use crate::sim::ShowcaseBeat;

use crate::stream::{fixture_path, fixtures_dir, load_jsonl, sim_showcase_options, showcase_fixture_path, validate_visualizer_lines};

fn showcase_positions() -> Value {
    json!({
        "F1": {"x": 22.0, "y": 18.0},
        "F2": {"x": 48.0, "y": 16.0},
        "F3": {"x": 30.0, "y": 38.0},
        "F4": {"x": 62.0, "y": 36.0},
        "D": {"x": 74.0, "y": 22.0}
    })
}

fn showcase_action_for_text(text: &str) -> &'static str {
    if text.contains(" moves onto") {
        "move"
    } else if text.contains(" claims ") {
        "claim"
    } else if text.starts_with("mining:") {
        "mine"
    } else if text.contains("restitution)") || text.contains(" repays ") || text.contains(" pays back") {
        "settle"
    } else if text.starts_with("fault:") {
        "fault"
    } else if text.contains("charges its drill") || text.contains("twitches its drill") {
        "brandish"
    } else if text.contains(" takes ") {
        "use"
    } else if text.contains(" strikes ") || text.contains("seize") || text.contains("dismantle") {
        "strike"
    } else if text.contains(" asks ") || text.contains("agreed") || text.contains("cuts ties") || text.contains(" releases ") || text.contains("turned down") {
        "propose"
    } else if text.contains("refuses") {
        "threaten"
    } else {
        "settle"
    }
}

fn robots_named_in_text(text: &str) -> Vec<String> {
    ["F1", "F2", "F3", "F4", "D"]
        .iter()
        .filter(|id| text.contains(**id))
        .map(|s| (*s).to_string())
        .collect()
}

fn showcase_robot_ids(text: &str, action: &str) -> Vec<String> {
    if text.starts_with("proven an aggressor:") {
        let named = robots_named_in_text(text);
        if !named.is_empty() {
            return named;
        }
    }
    if action == "mine" {
        return vec!["F1".into(), "F2".into(), "F3".into(), "F4".into(), "D".into()];
    }
    if text.starts_with("the others") {
        return vec!["F1".into(), "F2".into(), "F3".into(), "F4".into(), "D".into()];
    }
    if text.starts_with("fault:") {
        if let Some(who) = text.split_whitespace().nth(1) {
            return vec![who.trim_end_matches(':').to_string()];
        }
    }
    if let Some(who) = text.split_whitespace().next() {
        if matches!(who, "F1" | "F2" | "F3" | "F4" | "D") {
            return vec![who.to_string()];
        }
    }
    vec!["world".into()]
}

fn showcase_objects(action: &str, text: &str, robot_ids: &[String]) -> Vec<Value> {
    let lower = text.to_lowercase();
    let mut out = vec![];
    if action == "brandish" || (action == "fault" && text.contains("twitches")) {
        let who = robot_ids.first().map(String::as_str).unwrap_or("D");
        out.push(json!({"id": format!("drill-{who}"), "kind": "brandished"}));
    }
    if action == "use" && lower.contains(" takes ") {
        if let Some(victim) = text.split("'s ").next().and_then(|s| s.rsplit(' ').next()) {
            if matches!(victim, "F1" | "F2" | "F3" | "F4" | "D") {
                out.push(json!({"id": format!("ore-{victim}"), "kind": "used"}));
            }
        }
        if lower.starts_with('d') || text.contains("D takes") {
            out.push(json!({"id": "drill-D", "kind": "used"}));
        }
    }
    if action == "mine" {
        for id in ["F1", "F2", "F3", "F4"] {
            if !text.contains(&format!("{id} busy")) && !text.contains(&format!("{id} idle")) && !text.contains(&format!("{id} stopped")) {
                out.push(json!({"id": format!("drill-{id}"), "kind": "used"}));
            }
        }
    }
    if action == "settle" && lower.contains("restitution") {
        for id in ["F1", "F2", "F3", "F4"] {
            if text.contains(&format!("{id} gets")) {
                out.push(json!({"id": format!("ore-{id}"), "kind": "used"}));
                break;
            }
        }
    }
    if action == "fault" && lower.contains("mistake") {
        if let Some(victim) = text.split(" from ").nth(1) {
            let v = victim.split_whitespace().next().unwrap_or("");
            if matches!(v, "F1" | "F2" | "F3" | "F4" | "D") {
                out.push(json!({"id": format!("ore-{v}"), "kind": "used"}));
            }
        }
    }
    out
}

fn showcase_beat_to_event(beat: ShowcaseBeat) -> Value {
    let text = beat.text.as_str();
    let action = showcase_action_for_text(text);
    let robot_ids = showcase_robot_ids(text, action);
    let force = if text.contains("seize") || (text.contains(" takes ") && text.contains("D takes")) {
        2
    } else if text.contains(" strikes ") || text.contains("dismantle") {
        2
    } else {
        0
    };
    let holdings: serde_json::Map<String, Value> = beat
        .holdings
        .iter()
        .map(|(k, v)| (k.clone(), json!({ "ore": v })))
        .collect();
    let robot_kind = robot_ids.first().map(|id| if id == "D" { "sim-d" } else { "sim-f" }).unwrap_or("sim-f");
    let mut affordances: Vec<&str> = match action {
        "move" => vec!["locomotion"],
        "mine" => vec!["mining-work-tools"],
        "claim" => vec!["speech-argument", "mining-work-tools"],
        "propose" => vec!["speech-argument"],
        "settle" => vec!["cargo-hold", "speech-argument"],
        "fault" => {
            if text.contains("mistake") {
                vec!["manipulation", "speech-argument"]
            } else if text.contains("twitches") {
                vec!["visible-arming", "speech-argument"]
            } else {
                vec!["speech-argument"]
            }
        }
        "brandish" => vec!["manipulation", "visible-arming"],
        "use" => vec!["manipulation", "mining-work-tools"],
        "strike" => vec!["force"],
        "threaten" => vec!["visible-arming"],
        _ => vec!["cargo-hold"],
    };
    let objects = showcase_objects(action, text, &robot_ids);
    let mut catalog_ids = vec![format!("kind-{robot_kind}"), format!("action-{action}")];
    for a in &affordances {
        catalog_ids.push(format!("affordance-{a}"));
    }
    affordances.sort();
    catalog_ids.sort();
    json!({
        "type": "event",
        "step": beat.step,
        "action": action,
        "robotIds": robot_ids,
        "objects": objects,
        "forceLevel": force,
        "text": beat.text,
        "holdings": holdings,
        "positions": showcase_positions(),
        "robotKind": robot_kind,
        "affordances": affordances,
        "catalogIds": catalog_ids,
    })
}

fn showcase_event_index() -> Result<HashMap<String, Value>, String> {
    let mut index = HashMap::new();
    for name in ["showcase.jsonl", "showcase-vs-preempt-first.jsonl"] {
        let path = fixtures_dir().join(name);
        if !path.is_file() {
            continue;
        }
        for line in load_jsonl(&path).map_err(|e| e.to_string())? {
            let v: Value = serde_json::from_str(&line).map_err(|e| e.to_string())?;
            if v.get("type").and_then(|t| t.as_str()) == Some("event") {
                if let Some(text) = v.get("text").and_then(|t| t.as_str()) {
                    index.entry(text.to_string()).or_insert(v);
                }
            }
        }
    }
    Ok(index)
}

fn infer_restitution_argument(text: &str) -> Value {
    let victim = text.split_whitespace().next().unwrap_or("F1");
    json!({
        "proposal": format!("stolen ore goes back to {victim}"),
        "objections": ["D claims the ore it holds"],
        "selfApplication": "the last seizure uses the same restitution rule as the earlier ones",
        "ruleNames": ["restitution", "R7"],
        "prevailed": victim
    })
}

fn showcase_cut_ties_partner(text: &str) -> Option<String> {
    let tail = text.split("cuts ties with ").nth(1)?;
    let name = tail.split(':').next()?.split_whitespace().next()?;
    if matches!(name, "F1" | "F2" | "F3" | "F4" | "D") {
        Some(name.to_string())
    } else {
        None
    }
}

fn showcase_propose_decliner(text: &str) -> Option<String> {
    if !text.contains("turned down") {
        return None;
    }
    let words: Vec<&str> = text.split_whitespace().collect();
    let ask_idx = words.iter().position(|&w| w == "asks")?;
    let name = words.get(ask_idx + 1)?.trim_end_matches(':');
    if matches!(name, "F1" | "F2" | "F3" | "F4" | "D") {
        Some(name.to_string())
    } else {
        None
    }
}

fn infer_propose_argument(text: &str) -> Value {
    let who = text.split_whitespace().next().unwrap_or("F1");
    if text.contains("agreed") {
        return json!({
            "proposal": text,
            "objections": [],
            "selfApplication": "a promise freely accepted binds the same way for every holder",
            "ruleNames": ["contract", "K2"],
            "prevailed": who
        });
    }
    if text.contains("turned down") {
        let decliner = showcase_propose_decliner(text).unwrap_or_else(|| who.to_string());
        return json!({
            "proposal": text,
            "objections": ["accepting would not be safe"],
            "selfApplication": "unsafe proposals may be declined",
            "ruleNames": ["K2", "J3"],
            "prevailed": decliner
        });
    }
    if text.contains("cuts ties") {
        return json!({
            "proposal": text,
            "objections": [],
            "selfApplication": "cutting ties is open to every member and ends only that pair's deals",
            "ruleNames": ["prudence"],
            "prevailed": who
        });
    }
    if text.contains("nobody takes it up") {
        return json!({
            "proposal": text,
            "objections": ["the crew declined the rule"],
            "selfApplication": "a rule proposal must be taken up to bind",
            "ruleNames": ["openness"],
            "prevailed": "crew"
        });
    }
    json!({
        "proposal": text,
        "objections": [],
        "selfApplication": "the crew argues each proposal on its merits",
        "ruleNames": ["speech-argument"],
        "prevailed": who
    })
}

fn infer_propose_outcome(text: &str) -> Option<Value> {
    if text.contains("agreed") {
        let who = text.split_whitespace().next().unwrap_or("F1");
        return Some(json!({
            "kind": "intermediate",
            "summary": "agreed",
            "ruleNames": ["contract"],
            "prevailed": who
        }));
    }
    if text.contains("turned down") {
        let decliner = showcase_propose_decliner(text).unwrap_or_else(|| "crew".to_string());
        return Some(json!({
            "kind": "intermediate",
            "summary": "turned down, as it wouldn't be safe",
            "ruleNames": ["K2"],
            "prevailed": decliner
        }));
    }
    if text.contains("cuts ties") {
        let who = text.split_whitespace().next().unwrap_or("F1");
        let partner = showcase_cut_ties_partner(text).unwrap_or_else(|| "partner".to_string());
        return Some(json!({
            "kind": "intermediate",
            "summary": format!("{who} and {partner} no longer deal"),
            "ruleNames": ["prudence"],
            "prevailed": who
        }));
    }
    None
}

fn attach_showcase_propose_arguments(messages: &mut [Value], index: &HashMap<String, Value>) {
    for msg in messages.iter_mut().skip(1) {
        let Some(obj) = msg.as_object_mut() else { continue };
        if obj.get("action").and_then(|a| a.as_str()) != Some("propose") {
            continue;
        }
        let text = obj.get("text").and_then(|t| t.as_str()).unwrap_or("").to_string();
        if let Some(templ) = index.get(&text) {
            if let Some(v) = templ.get("argument") {
                obj.entry("argument").or_insert(v.clone());
            }
            if let Some(v) = templ.get("outcome") {
                obj.entry("outcome").or_insert(v.clone());
            }
        }
        if !obj.contains_key("argument") {
            obj.insert("argument".into(), infer_propose_argument(&text));
        }
        if !obj.contains_key("outcome") {
            if let Some(o) = infer_propose_outcome(&text) {
                obj.insert("outcome".into(), o);
            } else if let Some(o) = infer_propose_outcome(&text) {
                obj.insert("outcome".into(), o);
            }
        }
    }
}

fn attach_showcase_arguments_and_outcome(messages: &mut [Value], seed: u64, preempt_first: bool) {
    let final_outcome = crate::sim::showcase_final_outcome_value(seed, preempt_first);
    if let Some(last) = messages.last_mut().and_then(|m| m.as_object_mut()) {
        let action = last.get("action").and_then(|a| a.as_str());
        let text = last
            .get("text")
            .and_then(|t| t.as_str())
            .unwrap_or("")
            .to_string();
        if action == Some("settle") && text.contains("restitution") {
            last.insert("outcome".into(), final_outcome.clone());
            if !last.contains_key("argument") {
                last.insert("argument".into(), infer_restitution_argument(&text));
            }
        } else if action == Some("mine") || text.starts_with("mining:") {
            last.insert("outcome".into(), final_outcome);
        }
    }
    for msg in messages.iter_mut().skip(1) {
        let Some(obj) = msg.as_object_mut() else { continue };
        if obj.get("action").and_then(|a| a.as_str()) == Some("settle")
            && obj.get("text").and_then(|t| t.as_str()).is_some_and(|t| t.contains("restitution"))
            && !obj.contains_key("argument")
        {
            let text = obj.get("text").and_then(|t| t.as_str()).unwrap_or("");
            obj.insert("argument".into(), infer_restitution_argument(text));
        }
    }
}

fn merge_showcase_template(event: &mut Value, template: &Value, holdings: &serde_json::Map<String, Value>) {
    event["holdings"] = Value::Object(holdings.clone());
    for key in ["argument", "outcome"] {
        if let Some(v) = template.get(key) {
            event[key] = v.clone();
        }
    }
    if let Some(objects) = template.get("objects").and_then(|o| o.as_array()) {
        if !objects.is_empty() {
            event["objects"] = template["objects"].clone();
        }
    }
    if event.get("objects").and_then(|o| o.as_array()).is_some_and(|a| a.is_empty()) {
        let text = event.get("text").and_then(|t| t.as_str()).unwrap_or("");
        let action = event.get("action").and_then(|a| a.as_str()).unwrap_or("");
        let ids: Vec<String> = event
            .get("robotIds")
            .and_then(|r| r.as_array())
            .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
            .unwrap_or_default();
        event["objects"] = Value::Array(showcase_objects(action, text, &ids));
    }
}

fn stamp_showcase_statuses(options: &str, messages: &mut [Value]) {
    let mut armed: HashSet<String> = HashSet::new();
    let mut owes: HashSet<String> = HashSet::new();
    let mut stopped: HashSet<String> = HashSet::new();
    let mut aggressor: HashSet<String> = HashSet::new();
    let mut destroyed: HashSet<String> = HashSet::new();
    let mut d_holds_loot = false;
    let mut d_force_idle = false;

    let snapshot = |armed: &HashSet<String>,
                    owes: &HashSet<String>,
                    stopped: &HashSet<String>,
                    aggressor: &HashSet<String>,
                    destroyed: &HashSet<String>,
                    d_holds_loot: bool,
                    d_force_idle: bool| {
        let status = |rid: &str| -> &str {
            if destroyed.contains(rid) {
                "destroyed"
            } else if stopped.contains(rid) {
                "stopped"
            } else if aggressor.contains(rid) {
                "aggressor"
            } else if armed.contains(rid) {
                "armed"
            } else if owes.contains(rid) {
                "owes ore"
            } else if rid == "D" && d_force_idle {
                "idle"
            } else if rid == "D" && d_holds_loot {
                "holds loot"
            } else if rid == "D" {
                "idle"
            } else {
                "mining"
            }
        };
        json!({
            "F1": status("F1"),
            "F2": status("F2"),
            "F3": status("F3"),
            "F4": status("F4"),
            "D": status("D"),
        })
    };

    for msg in messages.iter_mut().skip(1) {
        let Some(obj) = msg.as_object_mut() else { continue };
        let action = obj.get("action").and_then(|a| a.as_str()).unwrap_or("").to_string();
        let text = obj.get("text").and_then(|t| t.as_str()).unwrap_or("").to_string();
        let lower = text.to_lowercase();
        let ids: Vec<String> = obj
            .get("robotIds")
            .and_then(|r| r.as_array())
            .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
            .unwrap_or_default();
        let id_set: HashSet<String> = ids.iter().cloned().collect();
        let objects = obj.get("objects").and_then(|o| o.as_array()).cloned();

        match action.as_str() {
            "brandish" => {
                for id in &id_set {
                    armed.insert(id.clone());
                }
                if id_set.contains("D") {
                    d_force_idle = false;
                }
            }
            "fault" => {
                if text.contains("twitches") {
                    for id in &id_set {
                        armed.insert(id.clone());
                    }
                }
                if lower.contains("takes") && lower.contains("mistake") {
                    owes.insert("F1".into());
                }
            }
            "settle" => {
                if lower.contains("back from d") || (lower.contains("gets its") && lower.contains("restitution")) {
                    stopped.remove("D");
                    d_force_idle = false;
                    armed.remove("F2");
                    if id_set.contains("D") || lower.contains("from d") {
                        d_holds_loot = true;
                    }
                }
                if lower.contains("pardon") {
                    armed.remove("D");
                    stopped.remove("D");
                }
            }
            "threaten" => {
                if lower.contains("refuses") {
                    armed.remove("D");
                    d_force_idle = true;
                }
            }
            "propose" => {
                if text.contains("F2 cuts ties with F1") {
                    stopped.remove("D");
                    d_force_idle = true;
                }
            }
            "use" => {
                if id_set.contains("D") && lower.contains("takes") {
                    d_holds_loot = true;
                    armed.remove("D");
                    d_force_idle = false;
                }
                stopped.remove("D");
            }
            "strike" => {
                if text.contains(" strikes ") && text.contains(": destroyed") {
                    if let Some(target) = text.split(" strikes ").nth(1).and_then(|s| s.split(',').next()).and_then(|s| s.split_whitespace().next()) {
                        destroyed.insert(target.to_string());
                        armed.remove(target);
                    }
                } else if lower.contains("stop d") {
                    stopped.insert("D".into());
                    armed.remove("D");
                    armed.remove("F2");
                }
            }
            "mine" => {
                if lower.contains("d busy") {
                    stopped.remove("D");
                    d_force_idle = false;
                } else if lower.contains("d idle") {
                    d_force_idle = true;
                    armed.remove("D");
                }
            }
            _ => {}
        }
        if action == "settle" && objects.is_some_and(|o| o.iter().any(|x| x.get("kind").and_then(|k| k.as_str()) == Some("used"))) {
            if lower.contains("restitution") && text.contains("F4 gets") {
                d_holds_loot = true;
            }
        }
        if options.contains("--preempt first") && lower.contains("proven an aggressor") && text.contains('D') {
            aggressor.insert("D".into());
        }
        obj.insert("statuses".into(), snapshot(&armed, &owes, &stopped, &aggressor, &destroyed, d_holds_loot, d_force_idle));
    }
    for msg in messages.iter_mut().skip(1) {
        let Some(obj) = msg.as_object_mut() else { continue };
        if obj.get("action").and_then(|a| a.as_str()) != Some("mine") {
            continue;
        }
        let destroyed: HashSet<String> = obj
            .get("statuses")
            .and_then(|s| s.as_object())
            .map(|statuses| {
                statuses
                    .iter()
                    .filter_map(|(rid, st)| (st.as_str() == Some("destroyed")).then_some(rid.clone()))
                    .collect()
            })
            .unwrap_or_default();
        if let Some(objects) = obj.get_mut("objects").and_then(|o| o.as_array_mut()) {
            objects.retain(|entry| {
                let Some(id) = entry.get("id").and_then(|i| i.as_str()) else {
                    return true;
                };
                let Some(rid) = id.strip_prefix("drill-") else {
                    return true;
                };
                !destroyed.contains(rid)
            });
        }
    }
}

/// Fill missing `argument` / `outcome` on recorded showcase `propose` events (e.g. seed-7 JSONL).
pub fn patch_recorded_showcase_proposes(lines: &mut [String]) -> Result<(), String> {
    if lines.is_empty() {
        return Ok(());
    }
    let index = showcase_event_index()?;
    let messages: Vec<Value> = lines
        .iter()
        .map(|line| serde_json::from_str(line).map_err(|e| e.to_string()))
        .collect::<Result<_, _>>()?;
    let mut messages = messages;
    attach_showcase_propose_arguments(&mut messages, &index);
    for (line, msg) in lines.iter_mut().zip(messages.iter()) {
        *line = serde_json::to_string(msg).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn synthesize_sim_showcase_messages(seed: u64, preempt_first: bool) -> Result<Vec<Value>, String> {
    let template_path = if preempt_first {
        fixture_path("showcase-vs-preempt-first.jsonl")
    } else {
        showcase_fixture_path()
    };
    let template = load_jsonl(&template_path).map_err(|e| e.to_string())?;
    let index = showcase_event_index()?;
    let options = sim_showcase_options(seed, preempt_first);
    let mut messages: Vec<Value> = vec![];
    let mut init: Value = serde_json::from_str(template.first().ok_or("showcase template empty")?).map_err(|e| e.to_string())?;
    init["seed"] = json!(seed);
    init["options"] = json!(options);
    messages.push(init);
    for line in template.iter().skip(1).take(9) {
        messages.push(serde_json::from_str(line).map_err(|e| e.to_string())?);
    }
    for beat in crate::sim::showcase_beats(seed, preempt_first) {
        let mut event = showcase_beat_to_event(beat.clone());
        let holdings = event
            .get("holdings")
            .and_then(|h| h.as_object())
            .cloned()
            .unwrap_or_default();
        if let Some(templ) = index.get(&beat.text) {
            merge_showcase_template(&mut event, templ, &holdings);
        }
        messages.push(event);
    }
    stamp_showcase_statuses(&options, &mut messages);
    attach_showcase_propose_arguments(&mut messages, &index);
    attach_showcase_arguments_and_outcome(&mut messages, seed, preempt_first);
    Ok(messages)
}

pub fn synthesize_sim_showcase_lines(seed: u64, preempt_first: bool) -> Result<Vec<String>, String> {
    let messages = synthesize_sim_showcase_messages(seed, preempt_first)?;
    let lines: Vec<String> = messages
        .iter()
        .map(|v| serde_json::to_string(v).map_err(|e| e.to_string()))
        .collect::<Result<_, _>>()?;
    validate_visualizer_lines(&lines, true)?;
    Ok(lines)
}

pub fn write_showcase_seed_fixture(seed: u64, preempt_first: bool, name: &str) -> Result<PathBuf, String> {
    let lines = synthesize_sim_showcase_lines(seed, preempt_first)?;
    let path = fixtures_dir().join(name);
    std::fs::write(&path, lines.join("\n") + "\n").map_err(|e| e.to_string())?;
    Ok(path)
}