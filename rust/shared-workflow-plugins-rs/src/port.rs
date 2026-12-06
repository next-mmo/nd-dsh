//! The Rust port of `src/shared/workflow-plugins.ts`.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};
use std::collections::HashSet;

const PROTOCOL: &str = "nd.workflow/1";
const ND_API_VERSION: &str = "1";
const METHODS: &[&str] = &["detect", "readSnapshot", "buildContext"];
const PERMISSIONS: &[&str] = &[
    "project.workflow.read",
    "board.project",
    "context.contribute",
];

fn is_js_ws(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{000B}' | '\u{000C}' | '\r' | ' ' | '\u{00A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_ws)
}

fn slice_utf16(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let units: Vec<u16> = s.encode_utf16().take(max).collect();
    String::from_utf16_lossy(&units)
}

fn is_marker(v: &Value) -> bool {
    v.as_object().is_some_and(|o| {
        o.len() == 1
            && [
                "$undefined",
                "$num",
                "$utf16",
                "$bigint",
                "$date",
                "$bytes",
                "$buffer",
                "$map",
                "$set",
            ]
            .iter()
            .any(|k| o.contains_key(*k))
    })
}

fn as_record(v: &Value) -> Option<&Map<String, Value>> {
    if is_marker(v) {
        return None;
    }
    v.as_object()
}

fn is_falsy(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Bool(b) => !b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f == 0.0 || f.is_nan()),
        Value::String(s) => s.is_empty(),
        Value::Array(_) => false,
        Value::Object(_) => {
            crate::js::is_undefined(v)
                || crate::js::as_number(v).is_some_and(|f| f == 0.0 || f.is_nan())
        }
    }
}

fn js_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => {
            if let Some(f) = n.as_f64()
                && f.is_finite()
                && f.fract() == 0.0
                && f.abs() < 1e21
            {
                return format!("{f:.0}");
            }
            n.to_string()
        }
        Value::Null => "null".into(),
        Value::Object(_) if crate::js::is_undefined(v) => "undefined".into(),
        Value::Object(o) => o
            .get("$num")
            .and_then(Value::as_str)
            .map_or_else(|| "[object Object]".into(), ToString::to_string),
        Value::Array(a) => a.iter().map(js_str).collect::<Vec<_>>().join(","),
    }
}

fn get_prop<'a>(obj: &'a Map<String, Value>, key: &str) -> &'a Value {
    static UNDEF: std::sync::LazyLock<Value> = std::sync::LazyLock::new(crate::js::undefined);
    obj.get(key).unwrap_or(&UNDEF)
}

fn req_string(v: &Value, label: &str, max: usize) -> Result<String, String> {
    let Some(s) = v.as_str() else {
        return Err(format!("{label} must be a non-empty string"));
    };
    let t = js_trim(s);
    if t.is_empty() {
        return Err(format!("{label} must be a non-empty string"));
    }
    Ok(slice_utf16(t, max))
}

fn opt_trimmed_str(v: &Value, max: usize) -> Option<String> {
    let t = js_trim(v.as_str()?);
    (!t.is_empty()).then(|| slice_utf16(t, max))
}

fn parse_string_list(
    v: &Value,
    label: &str,
    max_entries: usize,
    max_len: usize,
) -> Result<Option<Vec<String>>, String> {
    if v.is_null() || crate::js::is_undefined(v) {
        return Ok(None);
    }
    let Some(arr) = v.as_array() else {
        return Err(format!("{label} must be an array"));
    };
    Ok(Some(
        arr.iter()
            .take(max_entries)
            .filter_map(|e| opt_trimmed_str(e, max_len))
            .collect(),
    ))
}

fn clamp_number(v: &Value, label: &str, min: i64, max: i64) -> Result<i64, String> {
    let Some(f) = crate::js::as_number(v).filter(|n| n.is_finite()) else {
        return Err(format!("{label} must be a number"));
    };
    let rounded = (f + 0.5).floor() as i64;
    Ok(rounded.clamp(min, max))
}

fn is_valid_id(id: &str) -> bool {
    let b = id.as_bytes();
    (2..=128).contains(&b.len())
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b[1..].iter().all(|c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'.' | b'_' | b'-')
        })
}

fn is_valid_npm_pkg(pkg: &str) -> bool {
    let rest = if let Some(after_at) = pkg.strip_prefix('@') {
        let Some((scope, name)) = after_at.split_once('/') else {
            return false;
        };
        if scope.is_empty()
            || !scope
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return false;
        }
        name
    } else {
        pkg
    };
    !rest.is_empty()
        && rest.split('.').all(|seg| {
            !seg.is_empty()
                && seg
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
}

fn is_valid_iso_date(s: &str) -> bool {
    let t = js_trim(s);
    if t.is_empty() {
        return false;
    }
    let (date_part, time_part) = match t.split_once(['T', 't', ' ']) {
        Some((d, tm)) => (d, Some(tm)),
        None => (t, None),
    };
    let dp: Vec<&str> = date_part.split('-').collect();
    if dp.is_empty()
        || dp.len() > 3
        || dp[0].len() != 4
        || !dp[0].bytes().all(|b| b.is_ascii_digit())
    {
        return false;
    }
    if dp.len() >= 2 {
        let Ok(m) = dp[1].parse::<u32>() else {
            return false;
        };
        if dp[1].len() != 2 || !(1..=12).contains(&m) {
            return false;
        }
    }
    if dp.len() == 3 {
        let Ok(d) = dp[2].parse::<u32>() else {
            return false;
        };
        if dp[2].len() != 2 || !(1..=31).contains(&d) {
            return false;
        }
    }
    let Some(tm) = time_part else {
        return true;
    };
    let tm_core = tm
        .strip_suffix(['Z', 'z'])
        .or_else(|| {
            tm.rfind(['+', '-']).and_then(|pos| {
                let off = &tm[pos + 1..];
                (off.len() == 5 && off.as_bytes()[2] == b':' || off.len() == 4)
                    .then_some(&tm[..pos])
            })
        })
        .unwrap_or(tm);
    let parts: Vec<&str> = tm_core.split(':').collect();
    if !(2..=3).contains(&parts.len()) {
        return false;
    }
    let Ok(h) = parts[0].parse::<u32>() else {
        return false;
    };
    let Ok(min) = parts[1].parse::<u32>() else {
        return false;
    };
    if h > 24 || min > 59 {
        return false;
    }
    if parts.len() == 3 {
        let sec_str = parts[2].split('.').next().unwrap_or("");
        let Ok(sec) = sec_str.parse::<u32>() else {
            return false;
        };
        if sec > 59 {
            return false;
        }
    }
    true
}

/// Port of `workflowSnapshotKeyId` (`src/shared/workflow-plugins.ts:177`).
pub fn workflow_snapshot_key_id(key: serde_json::Value) -> Result<String, String> {
    if key.is_null() || crate::js::is_undefined(&key) {
        return Err("Cannot read properties of null (reading 'companyId')".into());
    }
    let obj = key.as_object();
    let get = |k: &str| {
        obj.and_then(|m| m.get(k))
            .map_or_else(|| "undefined".to_string(), js_str)
    };
    Ok(format!(
        "{}:{}:{}",
        get("companyId"),
        get("projectId"),
        get("pluginId")
    ))
}

fn parse_contributions(value: &Value) -> Result<Vec<Value>, String> {
    let Some(arr) = value.as_array().filter(|a| !a.is_empty() && a.len() <= 16) else {
        return Err("Workflow plugin manifest must declare 1-16 contributions".into());
    };
    let mut kinds = HashSet::new();
    let mut out = Vec::with_capacity(arr.len());
    for entry in arr {
        let Some(item) = as_record(entry) else {
            return Err("Each contribution must be an object".into());
        };
        let kind_val = get_prop(item, "kind");
        let Some(kind) = kind_val
            .as_str()
            .filter(|&k| matches!(k, "workflow" | "context" | "command"))
        else {
            return Err(format!(
                "Unsupported workflow contribution kind: {}",
                req_string(kind_val, "kind", 32)?
            ));
        };
        if !kinds.insert(kind) {
            return Err(format!("Duplicate workflow contribution kind: {kind}"));
        }
        let id = req_string(get_prop(item, "id"), "Contribution id", 128)?;
        let raw_methods = get_prop(item, "methods");
        let methods = if crate::js::is_undefined(raw_methods) {
            None
        } else {
            let list = raw_methods
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|m| {
                            m.as_str().filter(|s| METHODS.contains(s)).map(|s| json!(s))
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            let orig_len = match raw_methods {
                Value::Null => {
                    return Err("Cannot read properties of null (reading 'length')".into());
                }
                Value::Array(a) => Some(a.len()),
                _ => None,
            };
            if orig_len != Some(list.len()) {
                return Err("Workflow contribution declares an unsupported method".into());
            }
            Some(list)
        };
        let mut c = Map::new();
        c.insert("kind".into(), json!(kind));
        c.insert("id".into(), json!(id));
        if let Some(pv) = crate::js::as_number(get_prop(item, "protocolVersion"))
            .filter(|f| f.is_finite() && f.fract() == 0.0)
        {
            c.insert("protocolVersion".into(), crate::js::number(pv));
        }
        if let Some(m) = methods {
            c.insert("methods".into(), Value::Array(m));
        }
        if let Some(hc) = opt_trimmed_str(get_prop(item, "hostCommand"), 128) {
            c.insert("hostCommand".into(), json!(hc));
        }
        out.push(Value::Object(c));
    }
    Ok(out)
}

fn parse_permissions(value: &Value) -> Result<Vec<Value>, String> {
    let Some(arr) = value
        .as_array()
        .filter(|a| !a.is_empty() && a.len() <= PERMISSIONS.len())
    else {
        return Err("Workflow plugin must request between 1 and 4 known permissions".into());
    };
    let mut out: Vec<String> = Vec::new();
    for entry in arr {
        let Some(p) = entry.as_str().filter(|s| PERMISSIONS.contains(s)) else {
            return Err(format!(
                "Workflow plugin requested an unknown permission: {}",
                req_string(entry, "permission", 128)?
            ));
        };
        if !out.iter().any(|x| x == p) {
            out.push(p.to_string());
        }
    }
    Ok(out.into_iter().map(Value::String).collect())
}

fn parse_transport(value: &Value) -> Result<Value, String> {
    let Some(rec) = as_record(value) else {
        return Err("Workflow plugin transport is required".into());
    };
    if get_prop(rec, "kind").as_str() != Some("cli") {
        return Err("Only the CLI workflow transport is supported by this ND host".into());
    }
    let Some(req) = as_record(get_prop(rec, "requirements")) else {
        return Err("Workflow transport requirements are required".into());
    };
    if get_prop(req, "shell").as_bool() != Some(false) {
        return Err("Workflow CLI transport must require shell: false".into());
    }
    if get_prop(req, "fixedArgv").as_bool() != Some(true) {
        return Err("Workflow CLI transport must require fixed argv".into());
    }
    if get_prop(req, "noInstall").as_bool() != Some(true) {
        return Err(
            "Workflow CLI transport must require noInstall: ND never installs the upstream package"
                .into(),
        );
    }
    let Some(methods) = as_record(get_prop(rec, "methods")) else {
        return Err("Workflow transport method mapping is required".into());
    };
    for key in ["detect", "readSnapshot", "buildContext"] {
        if opt_trimmed_str(get_prop(methods, key), 64).is_none() {
            return Err(format!("Workflow transport must map the {key} method"));
        }
    }
    Ok(json!({
        "kind": "cli",
        "invocation": req_string(get_prop(rec, "invocation"), "Transport invocation", 512)?,
        "requirements": {
            "shell": false,
            "fixedArgv": true,
            "timeoutMs": clamp_number(get_prop(req, "timeoutMs"), "timeoutMs", 2_000, 60_000)?,
            "maxOutputBytes": clamp_number(get_prop(req, "maxOutputBytes"), "maxOutputBytes", 4_096, 8_000_000)?,
            "noInstall": true,
        },
        "methods": {
            "detect": req_string(get_prop(methods, "detect"), "detect method", 64)?,
            "readSnapshot": req_string(get_prop(methods, "readSnapshot"), "readSnapshot method", 64)?,
            "buildContext": req_string(get_prop(methods, "buildContext"), "buildContext method", 64)?,
        },
    }))
}

fn parse_upstream(value: &Value) -> Result<Option<Value>, String> {
    if value.is_null() || crate::js::is_undefined(value) {
        return Ok(None);
    }
    let Some(rec) = as_record(value) else {
        return Err("Workflow plugin upstream must be an object".into());
    };
    let pkg = req_string(get_prop(rec, "package"), "Upstream package", 128)?;
    if !is_valid_npm_pkg(&pkg) {
        return Err("Upstream package must be an npm package name".into());
    }
    let schemas: Vec<Value> = get_prop(rec, "supportedConfigSchemas")
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|e| {
                    crate::js::as_number(e)
                        .filter(|f| f.is_finite() && f.fract() == 0.0 && (0.0..=1000.0).contains(f))
                        .map(crate::js::number)
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(Some(json!({
        "package": pkg,
        "supportedConfigSchemas": schemas,
        "supportedModes": parse_string_list(get_prop(rec, "supportedModes"), "supportedModes", 16, 64)?.unwrap_or_default(),
        "taskPrefixes": parse_string_list(get_prop(rec, "taskPrefixes"), "taskPrefixes", 16, 64)?.unwrap_or_default(),
    })))
}

/// Port of `parseWorkflowPluginManifest` (`src/shared/workflow-plugins.ts:242`).
pub fn parse_workflow_plugin_manifest(
    value: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let Some(rec) = as_record(&value) else {
        return Err("Workflow plugin manifest must be an object".into());
    };
    let proto = get_prop(rec, "protocol");
    if proto.as_str() != Some(PROTOCOL) {
        return Err(format!(
            "Unsupported workflow plugin protocol: {}",
            req_string(proto, "protocol", 64)?
        ));
    }
    let id = req_string(get_prop(rec, "id"), "Plugin id", 128)?;
    if !is_valid_id(&id) {
        return Err(
            "Workflow plugin id must use lowercase letters, numbers, dots, dashes, or underscores"
                .into(),
        );
    }
    let version = req_string(get_prop(rec, "version"), "Plugin version", 64)?;
    if get_prop(rec, "surface").as_str() != Some("plugin") {
        return Err("Workflow plugin manifests must declare surface \"plugin\"".into());
    }
    let nd_api = get_prop(rec, "ndApiVersion");
    if nd_api.as_str() != Some(ND_API_VERSION) {
        return Err(format!(
            "Workflow plugin requires ND API {}, this ND host speaks {ND_API_VERSION}",
            req_string(nd_api, "ndApiVersion", 16)?
        ));
    }
    let description = req_string(get_prop(rec, "description"), "Description", 4_000)?;
    let contributions = parse_contributions(get_prop(rec, "contributions"))?;
    if !contributions.iter().any(|c| {
        c.get("kind").and_then(Value::as_str) == Some("workflow")
            && c.get("protocolVersion").and_then(Value::as_i64) == Some(1)
    }) {
        return Err(
            "Workflow plugin manifest must declare a workflow contribution with protocolVersion 1"
                .into(),
        );
    }
    let requested_permissions = parse_permissions(get_prop(rec, "requestedPermissions"))?;
    let transport = parse_transport(get_prop(rec, "transport"))?;
    let upstream = parse_upstream(get_prop(rec, "upstream"))?;
    let limitations = parse_string_list(get_prop(rec, "limitations"), "limitations", 16, 2_000)?;

    let mut out = Map::new();
    out.insert("protocol".into(), json!(PROTOCOL));
    out.insert("id".into(), json!(id));
    out.insert("version".into(), json!(version));
    out.insert("surface".into(), json!("plugin"));
    out.insert("ndApiVersion".into(), json!(ND_API_VERSION));
    out.insert("description".into(), json!(description));
    out.insert("contributions".into(), Value::Array(contributions));
    out.insert(
        "requestedPermissions".into(),
        Value::Array(requested_permissions),
    );
    out.insert("transport".into(), transport);
    if let Some(u) = upstream {
        out.insert("upstream".into(), u);
    }
    if let Some(l) = limitations {
        out.insert("limitations".into(), json!(l));
    }
    Ok(Value::Object(out))
}

/// Port of `parseWorkflowEnvelope` (`src/shared/workflow-plugins.ts:384`).
pub fn parse_workflow_envelope(
    value: serde_json::Value,
    expected: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let Some(rec) = as_record(&value) else {
        return Err("Workflow CLI result must be a JSON object".into());
    };
    let exp = expected.as_object();
    let exp_proto = exp
        .and_then(|e| e.get("protocol"))
        .cloned()
        .unwrap_or_else(crate::js::undefined);
    let exp_id = exp
        .and_then(|e| e.get("pluginId"))
        .cloned()
        .unwrap_or_else(crate::js::undefined);
    if get_prop(rec, "protocol") != &exp_proto {
        return Err(format!(
            "Workflow CLI result protocol mismatch: {}",
            req_string(get_prop(rec, "protocol"), "protocol", 64)?
        ));
    }
    let Some(plugin) = as_record(get_prop(rec, "plugin")) else {
        return Err("Workflow CLI result is missing plugin identity".into());
    };
    if get_prop(plugin, "id") != &exp_id {
        return Err(format!(
            "Workflow CLI result came from an unexpected plugin: {}",
            req_string(get_prop(plugin, "id"), "plugin id", 128)?
        ));
    }
    Ok(json!({
        "protocol": exp_proto,
        "plugin": {
            "id": exp_id,
            "version": req_string(get_prop(plugin, "version"), "plugin version", 64)?,
        },
        "root": req_string(get_prop(rec, "root"), "result root", 1_024)?,
        "diagnostics": parse_diagnostics(get_prop(rec, "diagnostics").clone())?,
    }))
}

/// Port of `parseWorkflowDetection` (`src/shared/workflow-plugins.ts:406`).
pub fn parse_workflow_detection(value: serde_json::Value) -> Result<serde_json::Value, String> {
    let Some(rec) = as_record(&value) else {
        return Err("Workflow detect result must be an object".into());
    };
    let supported = get_prop(rec, "supported").as_bool() == Some(true);
    let mut out = Map::new();
    out.insert("supported".into(), json!(supported));
    let raw_cfg = get_prop(rec, "config");
    if !crate::js::is_undefined(raw_cfg) {
        let Some(cfg) = as_record(raw_cfg) else {
            return Err("Workflow detect config must be an object".into());
        };
        let sv = crate::js::as_number(get_prop(cfg, "schemaVersion"))
            .filter(|f| f.is_finite() && f.fract() == 0.0)
            .map(crate::js::number)
            .unwrap_or_else(|| crate::js::number(f64::NAN));
        out.insert(
            "config".into(),
            json!({
                "schemaVersion": sv,
                "mode": req_string(get_prop(cfg, "mode"), "config mode", 64)?,
                "packageManager": req_string(get_prop(cfg, "packageManager"), "config packageManager", 32)?,
            }),
        );
    }
    Ok(Value::Object(out))
}

fn parse_reported_fact(v: &Value) -> (bool, Option<String>) {
    if let Some(s) = v.as_str() {
        let ex = slice_utf16(js_trim(s), 4_000);
        return (!ex.is_empty(), (!ex.is_empty()).then_some(ex));
    }
    let Some(rec) = as_record(v) else {
        return (false, None);
    };
    let ex = get_prop(rec, "excerpt")
        .as_str()
        .map(|s| slice_utf16(js_trim(s), 4_000))
        .unwrap_or_default();
    let recorded = get_prop(rec, "present").as_bool() == Some(true)
        || get_prop(rec, "recorded").as_bool() == Some(true)
        || !ex.is_empty();
    (recorded, (!ex.is_empty()).then_some(ex))
}

fn parse_task(v: &Value) -> Option<Value> {
    let rec = as_record(v)?;
    let lifecycle = get_prop(rec, "lifecycle")
        .as_str()
        .filter(|&l| matches!(l, "todo" | "wip" | "blocked" | "done"))?;
    let source_path = safe_source_path(get_prop(rec, "sourcePath").clone(), None)
        .ok()
        .filter(|s| !s.is_empty())?;
    let display = get_prop(rec, "displayStatus")
        .as_str()
        .filter(|&d| matches!(d, "ready" | "in_progress" | "blocked" | "completed"));
    let criteria: Vec<Value> = get_prop(rec, "criteria")
        .as_array()
        .map(|a| {
            a.iter()
                .take(100)
                .filter_map(|e| {
                    let item = as_record(e)?;
                    let txt = opt_trimmed_str(get_prop(item, "text"), 2_000)?;
                    Some(json!({ "text": txt, "checked": get_prop(item, "checked").as_bool() == Some(true) }))
                })
                .collect()
        })
        .unwrap_or_default();
    let (ev_rec, ev_ex) = parse_reported_fact(get_prop(rec, "evidence"));
    let (ha_rec, ha_ex) = parse_reported_fact(get_prop(rec, "humanAcceptance"));
    let title = req_string(get_prop(rec, "title"), "Task title", 512).ok()?;
    let prd_refs = parse_string_list(get_prop(rec, "prdRefs"), "prdRefs", 50, 256)
        .ok()?
        .unwrap_or_default();
    let scope = parse_string_list(get_prop(rec, "scope"), "scope", 50, 512)
        .ok()?
        .unwrap_or_default();

    let mut out = Map::new();
    out.insert(
        "key".into(),
        opt_trimmed_str(get_prop(rec, "key"), 64).map_or(Value::Null, Value::String),
    );
    out.insert("sourcePath".into(), json!(source_path));
    out.insert(
        "contentHash".into(),
        json!(
            get_prop(rec, "contentHash")
                .as_str()
                .map(|s| slice_utf16(s, 256))
                .unwrap_or_default()
        ),
    );
    out.insert("title".into(), json!(title));
    out.insert("lifecycle".into(), json!(lifecycle));
    if let Some(d) = display {
        out.insert("displayStatus".into(), json!(d));
    }
    out.insert(
        "archived".into(),
        json!(get_prop(rec, "archived").as_bool() == Some(true)),
    );
    out.insert(
        "legacyArchive".into(),
        json!(get_prop(rec, "legacyArchive").as_bool() == Some(true)),
    );
    out.insert("prdRefs".into(), json!(prd_refs));
    if let Some(oc) = opt_trimmed_str(get_prop(rec, "outcome"), 4_000) {
        out.insert("outcome".into(), json!(oc));
    }
    out.insert("scope".into(), json!(scope));
    out.insert("criteria".into(), Value::Array(criteria));
    if let Some(ex) = ev_ex {
        out.insert("evidence".into(), json!(ex));
    }
    if ev_rec {
        out.insert("evidencePresent".into(), json!(true));
    }
    if let Some(ex) = ha_ex {
        out.insert("humanAcceptance".into(), json!(ex));
    }
    if ha_rec {
        out.insert("humanAcceptanceRecorded".into(), json!(true));
    }
    out.insert(
        "diagnostics".into(),
        Value::Array(parse_diagnostics(get_prop(rec, "diagnostics").clone()).ok()?),
    );
    Some(Value::Object(out))
}

fn parse_prd(v: &Value) -> Option<Value> {
    let rec = as_record(v)?;
    let source_path = safe_source_path(get_prop(rec, "sourcePath").clone(), None)
        .ok()
        .filter(|s| !s.is_empty())?;
    let mut out = Map::new();
    out.insert(
        "key".into(),
        opt_trimmed_str(get_prop(rec, "key"), 64).map_or(Value::Null, Value::String),
    );
    out.insert("sourcePath".into(), json!(source_path));
    out.insert(
        "contentHash".into(),
        json!(
            get_prop(rec, "contentHash")
                .as_str()
                .map(|s| slice_utf16(s, 256))
                .unwrap_or_default()
        ),
    );
    out.insert(
        "title".into(),
        json!(opt_trimmed_str(get_prop(rec, "title"), 512).unwrap_or(source_path)),
    );
    if let Some(st) = opt_trimmed_str(get_prop(rec, "status"), 64) {
        out.insert("status".into(), json!(st));
    }
    out.insert(
        "inIndex".into(),
        json!(get_prop(rec, "inIndex").as_bool() == Some(true)),
    );
    if let Some(ist) = opt_trimmed_str(get_prop(rec, "indexStatus"), 64) {
        out.insert("indexStatus".into(), json!(ist));
    }
    if let Some(sum) = opt_trimmed_str(get_prop(rec, "summary"), 4_000) {
        out.insert("summary".into(), json!(sum));
    }
    Some(Value::Object(out))
}

/// Port of `parseWorkflowSnapshot` (`src/shared/workflow-plugins.ts:431`).
pub fn parse_workflow_snapshot(value: serde_json::Value) -> Result<serde_json::Value, String> {
    let Some(rec) = as_record(&value) else {
        return Err("Workflow snapshot must be an object".into());
    };
    let scanned_at = req_string(get_prop(rec, "scannedAt"), "scannedAt", 64)?;
    if !is_valid_iso_date(&scanned_at) {
        return Err("Workflow snapshot scannedAt must be an ISO timestamp".into());
    }
    let git = match as_record(get_prop(rec, "git")) {
        Some(g) => {
            let mut m = Map::new();
            m.insert(
                "available".into(),
                json!(get_prop(g, "available").as_bool() == Some(true)),
            );
            if let Some(b) = opt_trimmed_str(get_prop(g, "branch"), 256) {
                m.insert("branch".into(), json!(b));
            }
            if let Some(h) = opt_trimmed_str(get_prop(g, "head"), 64) {
                m.insert("head".into(), json!(h));
            }
            m.insert(
                "dirty".into(),
                json!(get_prop(g, "dirty").as_bool() == Some(true)),
            );
            Value::Object(m)
        }
        None => json!({ "available": false, "dirty": false }),
    };
    let mut diagnostics = parse_diagnostics(get_prop(rec, "diagnostics").clone())?;
    let mut tasks = Vec::new();
    if let Some(arr) = get_prop(rec, "tasks").as_array() {
        for entry in arr.iter().take(200) {
            if let Some(t) = parse_task(entry) {
                tasks.push(t);
            } else {
                diagnostics.push(json!({ "severity": "warning", "code": "invalid_task_record", "message": "A repository task record was malformed and was dropped from the snapshot." }));
            }
        }
        if arr.len() > 200 {
            diagnostics.push(json!({ "severity": "warning", "code": "scan_limit_exceeded", "message": "Snapshot contained more than 200 tasks; excess records were dropped." }));
        }
    }
    let mut prds = Vec::new();
    if let Some(arr) = get_prop(rec, "prds").as_array() {
        for entry in arr.iter().take(200) {
            if let Some(p) = parse_prd(entry) {
                prds.push(p);
            } else {
                diagnostics.push(json!({ "severity": "warning", "code": "invalid_prd_record", "message": "A repository PRD record was malformed and was dropped from the snapshot." }));
            }
        }
    }
    Ok(
        json!({ "version": 1, "scannedAt": scanned_at, "git": git, "stale": false, "tasks": tasks, "prds": prds, "diagnostics": diagnostics }),
    )
}

/// Port of `parseDiagnostics` (`src/shared/workflow-plugins.ts:574`).
pub fn parse_diagnostics(value: serde_json::Value) -> Result<Vec<serde_json::Value>, String> {
    let Some(arr) = value.as_array() else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for entry in arr.iter().take(100) {
        let Some(rec) = as_record(entry) else {
            continue;
        };
        let Some(severity) = get_prop(rec, "severity")
            .as_str()
            .filter(|&s| matches!(s, "info" | "warning" | "error"))
        else {
            continue;
        };
        let code =
            opt_trimmed_str(get_prop(rec, "code"), 128).unwrap_or_else(|| "unspecified".into());
        let message = get_prop(rec, "message")
            .as_str()
            .map(|s| slice_utf16(s, 4_000))
            .unwrap_or_else(|| code.clone());
        let mut d = Map::new();
        d.insert("severity".into(), json!(severity));
        d.insert("code".into(), json!(code));
        d.insert("message".into(), json!(message));
        if let Some(sp_raw) = get_prop(rec, "sourcePath")
            .as_str()
            .filter(|s| !js_trim(s).is_empty())
        {
            let safe = safe_source_path(json!(sp_raw), None)?;
            d.insert("sourcePath".into(), json!(safe));
        }
        out.push(Value::Object(d));
    }
    Ok(out)
}

/// Port of `safeSourcePath` (`src/shared/workflow-plugins.ts:596`).
pub fn safe_source_path(value: serde_json::Value, root: Option<String>) -> Result<String, String> {
    let Some(raw) = value.as_str() else {
        return Ok(String::new());
    };
    let trimmed = js_trim(raw);
    if trimmed.is_empty() || trimmed.encode_utf16().count() > 1_024 {
        return Ok(String::new());
    }
    let normalized = trimmed.replace('\\', "/");
    if normalized.contains('\0') {
        return Ok(String::new());
    }
    let b = normalized.as_bytes();
    let is_abs =
        (b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':') || normalized.starts_with('/');
    if is_abs {
        let Some(r) = root.filter(|s| !s.is_empty()) else {
            return Ok(String::new());
        };
        let root_norm = r.replace('\\', "/");
        let root_norm = root_norm.trim_end_matches('/');
        let value_norm = normalized.trim_end_matches('/');
        if value_norm != root_norm && !value_norm.starts_with(&format!("{root_norm}/")) {
            return Ok(String::new());
        }
        return Ok(normalized);
    }
    let segments: Vec<&str> = normalized.split('/').filter(|s| !s.is_empty()).collect();
    if segments.contains(&"..") {
        return Ok(String::new());
    }
    Ok(segments.join("/"))
}

/// Port of `projectRepositoryBoard` (`src/shared/workflow-plugins.ts:644`).
pub fn project_repository_board(
    snapshot: serde_json::Value,
    key_prefix: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let prefix = if crate::js::is_undefined(&key_prefix) {
        "repo".to_string()
    } else {
        js_str(&key_prefix)
    };
    let mut cols: [Vec<Value>; 6] = Default::default();
    if is_falsy(&snapshot) {
        return Ok(
            json!({ "ready": [], "in_progress": [], "review": [], "blocked": [], "completed": [], "needs_attention": [] }),
        );
    }
    let Some(tasks) = snapshot
        .as_object()
        .and_then(|o| o.get("tasks"))
        .and_then(Value::as_array)
    else {
        return Err("snapshot.tasks is not iterable".into());
    };
    for task in tasks {
        let Some(t) = as_record(task) else {
            return Err("Cannot read properties of null".into());
        };
        let mut warnings = Vec::new();
        let mut needs_attention = false;
        let key_val = get_prop(t, "key");
        if is_falsy(key_val) {
            needs_attention = true;
            warnings.push(json!(
                "Unnumbered task record; needs an explicit mapping before it can be tracked."
            ));
        }
        let disp_val = get_prop(t, "displayStatus");
        if is_falsy(disp_val) {
            needs_attention = true;
            warnings.push(json!(
                "Source lifecycle is ambiguous; no status is invented for it."
            ));
        }
        let Some(diags) = get_prop(t, "diagnostics").as_array() else {
            return Err("task.diagnostics is not iterable".into());
        };
        for d in diags {
            let Some(dr) = as_record(d) else {
                return Err("Cannot read properties of null (reading 'severity')".into());
            };
            let sev = get_prop(dr, "severity").as_str().unwrap_or("");
            if sev == "error" {
                needs_attention = true;
            }
            if sev != "info" {
                warnings.push(get_prop(dr, "message").clone());
            }
        }
        let legacy_archive = !is_falsy(get_prop(t, "legacyArchive"));
        if legacy_archive {
            warnings.push(json!(
                "Legacy archived record retains its original in-progress filename."
            ));
        }
        let has_acceptance = !is_falsy(get_prop(t, "humanAcceptance"))
            || get_prop(t, "humanAcceptanceRecorded").as_bool() == Some(true);
        let col_str = if is_falsy(disp_val) {
            None
        } else {
            Some(js_str(disp_val))
        };
        if col_str.as_deref() == Some("completed") && !has_acceptance {
            warnings.push(json!("Source-reported completion without an explicit human acceptance record; acceptance is not implied."));
        }
        let Some(crit_arr) = get_prop(t, "criteria").as_array() else {
            return Err("Cannot read properties of null (reading 'length')".into());
        };
        let mut checked = 0usize;
        for c in crit_arr {
            let Some(cr) = as_record(c) else {
                return Err("Cannot read properties of null (reading 'checked')".into());
            };
            if !is_falsy(get_prop(cr, "checked")) {
                checked += 1;
            }
        }
        let sp = get_prop(t, "sourcePath").clone();
        let card_key_tail = if key_val.is_null() || crate::js::is_undefined(key_val) {
            js_str(&sp)
        } else {
            js_str(key_val)
        };
        let column_val = col_str.clone().unwrap_or_else(|| "ready".into());
        let card = json!({
            "key": format!("{prefix}:{card_key_tail}"),
            "sourcePath": sp,
            "title": get_prop(t, "title"),
            "lifecycle": get_prop(t, "lifecycle"),
            "column": column_val,
            "needsAttention": needs_attention,
            "legacyArchive": legacy_archive,
            "sourceReported": true,
            "criteriaTotal": crit_arr.len(),
            "criteriaChecked": checked,
            "hasEvidence": !is_falsy(get_prop(t, "evidence")) || get_prop(t, "evidencePresent").as_bool() == Some(true),
            "humanAcceptance": has_acceptance,
            "prdRefs": get_prop(t, "prdRefs"),
            "warnings": warnings,
        });
        let idx = if needs_attention {
            5
        } else {
            match col_str.as_deref() {
                Some("ready") => 0,
                Some("in_progress") => 1,
                Some("review") => 2,
                Some("blocked") => 3,
                Some("completed") => 4,
                _ => return Err("Cannot read properties of undefined (reading 'push')".into()),
            }
        };
        cols[idx].push(card);
    }
    Ok(
        json!({ "ready": cols[0], "in_progress": cols[1], "review": cols[2], "blocked": cols[3], "completed": cols[4], "needs_attention": cols[5] }),
    )
}

#[cfg(test)]
mod tests {
    use super::{
        parse_workflow_detection, parse_workflow_envelope, parse_workflow_plugin_manifest,
        parse_workflow_snapshot, project_repository_board, safe_source_path,
        workflow_snapshot_key_id,
    };
    use serde_json::json;

    #[test]
    fn validates_key_id_and_safe_source_path() {
        assert_eq!(
            workflow_snapshot_key_id(json!({"companyId":"c","projectId":"p","pluginId":"w"}))
                .unwrap(),
            "c:p:w"
        );
        assert_eq!(
            safe_source_path(json!("C:\\proj\\a.md"), Some("C:/proj".into())).unwrap(),
            "C:/proj/a.md"
        );
        assert_eq!(safe_source_path(json!("../escape.md"), None).unwrap(), "");
    }

    #[test]
    fn parses_manifest_envelope_detection_snapshot_and_board() {
        let m = json!({
            "protocol": "nd.workflow/1", "id": "agent-workflow", "version": "0.1.0", "surface": "plugin",
            "ndApiVersion": "1", "description": "desc",
            "contributions": [{"kind": "workflow", "id": "scrum", "protocolVersion": 1}],
            "requestedPermissions": ["project.workflow.read"],
            "transport": { "kind": "cli", "invocation": "cmd", "requirements": { "shell": false, "fixedArgv": true, "timeoutMs": 1, "maxOutputBytes": 1, "noInstall": true }, "methods": { "detect": "d", "readSnapshot": "s", "buildContext": "b" } }
        });
        let parsed = parse_workflow_plugin_manifest(m).unwrap();
        assert_eq!(parsed["transport"]["requirements"]["timeoutMs"], 2_000);
        assert!(parse_workflow_envelope(json!({"protocol":"nd.workflow/1","plugin":{"id":"w","version":"1"},"root":"/","diagnostics":[]}), json!({"protocol":"nd.workflow/1","pluginId":"w"})).is_ok());
        assert!(
            parse_workflow_detection(json!({"supported":false})).unwrap()["supported"] == false
        );
        let snap = parse_workflow_snapshot(json!({"scannedAt":"2026-09-06T12:00:00.000Z","git":{"available":true,"dirty":false},"tasks":[{"sourcePath":"t1.md","title":"T1","lifecycle":"todo","displayStatus":"ready","criteria":[]}],"prds":[],"diagnostics":[]})).unwrap();
        let board = project_repository_board(snap, json!("repo")).unwrap();
        assert_eq!(board["needs_attention"].as_array().unwrap().len(), 1);
    }
}
