//! The Rust port of `src/shared/session-date-group.ts`.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

const DAY_MS: f64 = 86_400_000.0;
const GROUPS: &[&str] = &[
    "Today",
    "Yesterday",
    "Last 7 days",
    "Last 30 days",
    "Earlier",
];

#[cfg(target_arch = "wasm32")]
fn start_of_day(ts: f64) -> f64 {
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ts));
    d.set_hours(0);
    d.set_minutes(0);
    d.set_seconds(0);
    d.set_milliseconds(0);
    d.get_time()
}

#[cfg(not(target_arch = "wasm32"))]
fn start_of_day(ts: f64) -> f64 {
    use chrono::{Local, TimeZone};
    if !ts.is_finite() {
        return f64::NAN;
    }
    let Some(dt) = Local.timestamp_millis_opt(ts.trunc() as i64).single() else {
        return f64::NAN;
    };
    let Some(mid) = dt.date_naive().and_hms_opt(0, 0, 0) else {
        return f64::NAN;
    };
    Local
        .from_local_datetime(&mid)
        .earliest()
        .map(|d| d.timestamp_millis() as f64)
        .unwrap_or(f64::NAN)
}

/// Port of `sessionAgeInDays` (`src/shared/session-date-group.ts:45`).
pub fn session_age_in_days(updated_at: f64, now: f64) -> Result<f64, String> {
    let diff = (start_of_day(now) - start_of_day(updated_at)) / DAY_MS;
    if !diff.is_finite() {
        return Ok(f64::NAN);
    }
    let rounded = (diff + 0.5).floor().max(0.0);
    Ok(if rounded == 0.0 { 0.0 } else { rounded })
}

/// Port of `sessionDateGroup` (`src/shared/session-date-group.ts:50`).
pub fn session_date_group(updated_at: f64, now: f64) -> Result<Value, String> {
    let d = session_age_in_days(updated_at, now)?;
    let g = if d == 0.0 {
        "Today"
    } else if d == 1.0 {
        "Yesterday"
    } else if d < 7.0 {
        "Last 7 days"
    } else if d < 30.0 {
        "Last 30 days"
    } else {
        "Earlier"
    };
    Ok(Value::String(g.into()))
}

fn is_null(v: &Value) -> bool {
    matches!(v, Value::Null)
        || v.as_object()
            .is_some_and(|m| m.len() == 1 && m.contains_key("$undefined"))
}

fn js_f64(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::Object(m)) if m.len() == 1 => match m.get("$num").and_then(Value::as_str) {
            Some("Infinity") => f64::INFINITY,
            Some("-Infinity") => f64::NEG_INFINITY,
            Some("-0") => -0.0,
            _ => f64::NAN,
        },
        _ => f64::NAN,
    }
}

fn entry_ts(entry: &Value) -> Result<f64, String> {
    if is_null(entry) {
        return Err("TypeError: Cannot read properties of null (reading 'updatedAt')".into());
    }
    Ok(entry
        .as_object()
        .map_or(f64::NAN, |o| js_f64(o.get("updatedAt"))))
}

fn sort_desc(entries: &mut [Value]) -> Result<(), String> {
    let n = entries.len();
    let mut keys = entries
        .iter()
        .map(entry_ts)
        .collect::<Result<Vec<_>, _>>()?;
    if n < 2 {
        return Ok(());
    }
    let mut run = 2usize;
    if keys[0] - keys[1] < 0.0 {
        while run < n && keys[run - 1] - keys[run] < 0.0 {
            run += 1;
        }
        entries[..run].reverse();
        keys[..run].reverse();
    } else {
        while run < n && (keys[run - 1] - keys[run]).partial_cmp(&0.0) != Some(Ordering::Less) {
            run += 1;
        }
    }
    for i in run..n {
        let k = keys[i];
        let (mut lo, mut hi) = (0usize, i);
        while lo < hi {
            let mid = lo + ((hi - lo) >> 1);
            if keys[mid] - k < 0.0 {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        entries[lo..=i].rotate_right(1);
        keys[lo..=i].rotate_right(1);
    }
    Ok(())
}

fn bucket_vec(mut entries: Vec<Value>, now: f64) -> Result<Vec<Value>, String> {
    sort_desc(&mut entries)?;
    let mut buckets: HashMap<&str, Vec<Value>> = HashMap::new();
    for entry in entries {
        let g = session_date_group(entry_ts(&entry)?, now)?;
        let gs = g.as_str().unwrap_or("Earlier");
        let key = GROUPS
            .iter()
            .copied()
            .find(|&x| x == gs)
            .unwrap_or("Earlier");
        buckets.entry(key).or_default().push(entry);
    }
    Ok(GROUPS
        .iter()
        .filter_map(|&g| buckets.remove(g).map(|e| json!({"group": g, "entries": e})))
        .collect())
}

/// Port of `bucketEntriesByDate` (`src/shared/session-date-group.ts:96`).
pub fn bucket_entries_by_date(entries: Value, now: f64) -> Result<Vec<Value>, String> {
    let vec = match entries {
        Value::Array(arr) => arr,
        Value::String(s) => s.chars().map(|c| Value::String(c.to_string())).collect(),
        _ => return Err("TypeError: entries is not iterable".into()),
    };
    bucket_vec(vec, now)
}

fn str_prop<'a>(obj: Option<&'a Map<String, Value>>, key: &str, default: &'a str) -> &'a str {
    obj.and_then(|o| o.get(key))
        .and_then(Value::as_str)
        .unwrap_or(default)
}

fn to_entries(harness_nodes: &[Value], engine_sessions: &[Value]) -> Result<Vec<Value>, String> {
    let mut out = Vec::with_capacity(harness_nodes.len() + engine_sessions.len());
    for node in harness_nodes {
        let no = node
            .as_object()
            .ok_or("TypeError: Cannot read properties of null (reading 'session')")?;
        let s = no
            .get("session")
            .and_then(Value::as_object)
            .ok_or("TypeError: Cannot read properties of undefined (reading 'sessionId')")?;
        let sid = str_prop(Some(s), "sessionId", "");
        let ts = s
            .get("updatedAt")
            .cloned()
            .unwrap_or(json!({"$undefined": true}));
        out.push(json!({"kind": "harness", "key": format!("harness:{sid}"), "updatedAt": ts, "node": node}));
    }
    for s in engine_sessions {
        if is_null(s) {
            return Err("TypeError: Cannot read properties of null (reading 'sessionId')".into());
        }
        let so = s.as_object();
        let sid = str_prop(so, "sessionId", "undefined");
        let ts = so
            .and_then(|o| o.get("updatedAt"))
            .cloned()
            .unwrap_or(json!({"$undefined": true}));
        out.push(json!({"kind": "engine", "key": format!("engine:{sid}"), "updatedAt": ts, "session": s}));
    }
    Ok(out)
}

/// Port of `groupSessionsByDate` (`src/shared/session-date-group.ts:113`).
pub fn group_sessions_by_date(
    harness_nodes: Vec<Value>,
    engine_sessions: Vec<Value>,
    now: f64,
) -> Result<Vec<Value>, String> {
    bucket_vec(to_entries(&harness_nodes, &engine_sessions)?, now)
}

fn lookup_sp(sp: &Value, sid: &str) -> Result<Option<String>, String> {
    if is_null(sp) {
        return Err("TypeError: Cannot read properties of null".into());
    }
    Ok(match sp {
        Value::Object(m) => m.get(sid).and_then(Value::as_str).map(str::to_string),
        Value::Array(a) => sid
            .parse::<usize>()
            .ok()
            .and_then(|i| a.get(i))
            .and_then(Value::as_str)
            .map(str::to_string),
        _ => None,
    })
}

fn resolve_projects(
    items: &[Value],
    sp: &Value,
) -> Result<HashMap<String, Option<String>>, String> {
    let mut by_id: HashMap<String, &Map<String, Value>> = HashMap::new();
    let mut order = Vec::with_capacity(items.len());
    for item in items {
        if is_null(item) {
            return Err("TypeError: Cannot read properties of null (reading 'sessionId')".into());
        }
        let sid = str_prop(item.as_object(), "sessionId", "undefined").to_string();
        if let Some(o) = item.as_object() {
            by_id.insert(sid.clone(), o);
        }
        order.push(sid);
    }
    let mut resolved = HashMap::new();
    fn go(
        sid: &str,
        by_id: &HashMap<String, &Map<String, Value>>,
        sp: &Value,
        res: &mut HashMap<String, Option<String>>,
        trail: &mut HashSet<String>,
    ) -> Result<Option<String>, String> {
        if let Some(c) = res.get(sid) {
            return Ok(c.clone());
        }
        if let Some(d) = lookup_sp(sp, sid)? {
            res.insert(sid.into(), Some(d.clone()));
            return Ok(Some(d));
        }
        if trail.contains(sid) {
            return Ok(None);
        }
        let parent = by_id
            .get(sid)
            .copied()
            .filter(|o| str_prop(Some(o), "origin", "") == "subagent")
            .and_then(|o| o.get("parentSessionId"))
            .and_then(Value::as_str);
        let Some(p) = parent else {
            res.insert(sid.into(), None);
            return Ok(None);
        };
        trail.insert(sid.into());
        let inh = go(p, by_id, sp, res, trail)?;
        trail.remove(sid);
        res.insert(sid.into(), inh.clone());
        Ok(inh)
    }
    for sid in order {
        let _ = go(&sid, &by_id, sp, &mut resolved, &mut HashSet::new())?;
    }
    Ok(resolved)
}

/// Port of `groupSessionsByProject` (`src/shared/session-date-group.ts:132`).
pub fn group_sessions_by_project(
    projects: Vec<Value>,
    harness_nodes: Vec<Value>,
    harness_sessions: Vec<Value>,
    engine_sessions: Vec<Value>,
    session_projects: Value,
    now: f64,
) -> Result<Vec<Value>, String> {
    if is_null(&session_projects) {
        return Err("TypeError: Cannot read properties of null".into());
    }
    let resolved = resolve_projects(&harness_sessions, &session_projects)?;
    let (mut project_ids, mut first_id, mut has_personal) = (HashSet::new(), None, false);
    for p in &projects {
        let pid = str_prop(
            Some(
                p.as_object()
                    .ok_or("TypeError: Cannot read properties of null (reading 'id')")?,
            ),
            "id",
            "",
        )
        .to_string();
        if first_id.is_none() {
            first_id = Some(pid.clone());
        }
        if pid == "personal" {
            has_personal = true;
        }
        project_ids.insert(pid);
    }
    let personal_id = if has_personal {
        Some("personal".into())
    } else {
        first_id
    };
    let mut by_project: HashMap<String, Vec<Value>> = HashMap::new();
    for entry in to_entries(&harness_nodes, &engine_sessions)? {
        let pid = if entry.get("kind").and_then(Value::as_str) == Some("harness") {
            let sid = entry
                .get("node")
                .and_then(|n| n.get("session"))
                .and_then(|s| s.get("sessionId"))
                .and_then(Value::as_str)
                .unwrap_or("");
            resolved.get(sid).and_then(|v| v.clone())
        } else {
            let sid = entry
                .get("session")
                .and_then(|s| s.get("sessionId"))
                .and_then(Value::as_str)
                .unwrap_or("undefined");
            lookup_sp(&session_projects, sid)?
        };
        if let Some(owner) = pid
            .filter(|id| project_ids.contains(id))
            .or_else(|| personal_id.clone())
            .filter(|id| !id.is_empty())
        {
            by_project.entry(owner).or_default().push(entry);
        }
    }
    projects
        .into_iter()
        .map(|p| {
            let mut obj = p
                .as_object()
                .cloned()
                .ok_or("TypeError: Cannot spread null")?;
            let pid = str_prop(Some(&obj), "id", "").to_string();
            let mut entries = by_project.get(&pid).cloned().unwrap_or_default();
            sort_desc(&mut entries)?;
            let groups = bucket_vec(entries.clone(), now)?;
            obj.insert("entries".into(), Value::Array(entries));
            obj.insert("groups".into(), Value::Array(groups));
            Ok(Value::Object(obj))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn groups_by_date_and_project() {
        let now = 1_700_000_000_000.0;
        assert_eq!(session_age_in_days(now, now).unwrap(), 0.0);
        assert_eq!(session_date_group(now, now).unwrap(), json!("Today"));
        let res = group_sessions_by_project(
            vec![
                json!({"id":"personal","name":"P","active":false}),
                json!({"id":"p1","name":"P1","active":true}),
            ],
            vec![json!({"session":{"sessionId":"h1","updatedAt":now-1000.0}})],
            vec![json!({"sessionId":"h1","updatedAt":now-1000.0})],
            vec![json!({"sessionId":"e1","updatedAt":now-DAY_MS})],
            json!({"h1":"p1"}),
            now,
        )
        .unwrap();
        assert_eq!(res[0]["entries"].as_array().unwrap().len(), 1);
        assert_eq!(res[1]["entries"].as_array().unwrap().len(), 1);
    }
}
