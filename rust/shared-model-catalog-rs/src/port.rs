//! The Rust port of `src/shared/model-catalog.ts`.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

const DS_ROUTE: &str = "deepseek-official";

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

fn is_marker(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')))
}

fn prop<'a>(v: &'a Value, k: &str) -> Result<Option<&'a Value>, String> {
    if v.is_null() || crate::js::is_undefined(v) {
        return Err(format!("TypeError: Cannot read '{k}' of null/undefined"));
    }
    Ok(match v {
        Value::Object(m) if !is_marker(v) => m.get(k),
        _ => None,
    })
}

fn is_ds(v: Option<&Value>) -> bool {
    matches!(v.and_then(Value::as_str), Some("deepseek" | DS_ROUTE))
}

fn spread(v: &Value) -> Map<String, Value> {
    match v {
        Value::Object(m) if !is_marker(v) => m.clone(),
        Value::Array(a) => a
            .iter()
            .enumerate()
            .map(|(i, x)| (i.to_string(), x.clone()))
            .collect(),
        _ => Map::new(),
    }
}

fn norm(v: Option<&Value>) -> Option<&Value> {
    v.filter(|x| !crate::js::is_undefined(x))
}

fn truthy(v: Option<&Value>) -> bool {
    match norm(v) {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// Port of `restrictDeepSeekCatalog` (`src/shared/model-catalog.ts:14`).
pub fn restrict_deep_seek_catalog(
    catalog: serde_json::Value,
    providers: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let Value::Array(providers_arr) = &providers else {
        return Err("TypeError: providers.find is not a function".to_string());
    };
    let mut ds_provider: Option<&Value> = None;
    for p in providers_arr {
        if is_ds(prop(p, "id")?) {
            ds_provider = Some(p);
            break;
        }
    }
    let ds_enabled = ds_provider
        .and_then(|p| p.get("enabled"))
        .and_then(Value::as_bool)
        == Some(true);

    let mut configured_model: Option<String> = None;
    if ds_enabled && let Some(p) = ds_provider {
        let Some(Value::Array(models)) = prop(p, "models")? else {
            return Err("TypeError: models.find is not a function".to_string());
        };
        for m in models {
            let Some(Value::String(id)) = prop(m, "id")? else {
                return Err("TypeError: model.id.trim is not a function".to_string());
            };
            let t = js_trim(id);
            if !t.is_empty() {
                configured_model = Some(t.to_string());
                break;
            }
        }
    }

    let Some(Value::Array(groups_arr)) = prop(&catalog, "groups")? else {
        return Err("TypeError: catalog.groups.map is not a function".to_string());
    };

    let mut filtered_groups = Vec::with_capacity(groups_arr.len());
    for group in groups_arr {
        let gid = prop(group, "id")?;
        if is_ds(gid) {
            if !ds_enabled {
                continue;
            }
            let active_model = match &configured_model {
                Some(cfg) => cfg.clone(),
                None => {
                    let cur = prop(&catalog, "current")?
                        .ok_or_else(|| "TypeError: catalog.current is undefined".to_string())?;
                    if prop(cur, "provider")?.and_then(Value::as_str) == Some(DS_ROUTE) {
                        match prop(cur, "model")? {
                            Some(Value::String(s)) => js_trim(s).to_string(),
                            _ => {
                                return Err(
                                    "TypeError: catalog.current.model.trim is not a function"
                                        .to_string(),
                                );
                            }
                        }
                    } else {
                        String::new()
                    }
                }
            };
            let Some(Value::Array(g_models)) = prop(group, "models")? else {
                return Err("TypeError: group.models.find is not a function".to_string());
            };
            let mut active_entry: Option<&Value> = None;
            for m in g_models {
                if prop(m, "id")?.and_then(Value::as_str) == Some(active_model.as_str()) {
                    active_entry = Some(m);
                    break;
                }
            }
            let mut out_group = spread(group);
            if !active_model.is_empty() {
                let entry = active_entry.cloned().unwrap_or_else(
                    || serde_json::json!({ "id": active_model, "name": active_model }),
                );
                out_group.insert("models".to_string(), Value::Array(vec![entry]));
            } else {
                out_group.insert("models".to_string(), Value::Array(g_models.clone()));
            }
            filtered_groups.push(Value::Object(out_group));
        } else {
            let mut matched: Option<&Value> = None;
            for p in providers_arr {
                if norm(prop(p, "id")?) == norm(gid) {
                    matched = Some(p);
                    break;
                }
            }
            if let Some(p) = matched
                && !truthy(prop(p, "enabled")?)
            {
                continue;
            }
            filtered_groups.push(group.clone());
        }
    }

    let mut next_current = prop(&catalog, "current")?.map(spread).unwrap_or_default();
    if is_ds(next_current.get("provider")) && !ds_enabled {
        let fg = filtered_groups.first();
        let fm = fg
            .and_then(|g| g.get("models"))
            .and_then(Value::as_array)
            .and_then(|a| a.first());
        if let (Some(g), Some(m)) = (fg, fm) {
            let pid = prop(g, "id")?.cloned().unwrap_or_else(crate::js::undefined);
            let mid = prop(m, "id")?.cloned().unwrap_or_else(crate::js::undefined);
            next_current = Map::from_iter([("provider".into(), pid), ("model".into(), mid)]);
        } else {
            next_current = Map::from_iter([
                ("provider".into(), Value::String(String::new())),
                ("model".into(), Value::String(String::new())),
            ]);
        }
    }

    let next_failures = match norm(prop(&catalog, "failures")?) {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(items)) => {
            let mut out = Vec::with_capacity(items.len());
            for f in items {
                if !(is_ds(prop(f, "id")?) && !ds_enabled) {
                    out.push(f.clone());
                }
            }
            out
        }
        Some(_) => return Err("TypeError: catalog.failures?.filter is not a function".to_string()),
    };

    let mut out = spread(&catalog);
    out.insert("current".into(), Value::Object(next_current));
    out.insert("groups".into(), Value::Array(filtered_groups));
    out.insert("failures".into(), Value::Array(next_failures));
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::restrict_deep_seek_catalog;
    use serde_json::json;

    #[test]
    fn restricts_and_filters_deepseek() {
        let cat = json!({
            "current": { "provider": "deepseek-official", "model": "deepseek-chat" },
            "routable": true,
            "groups": [
                { "id": "deepseek-official", "name": "DS", "models": [{ "id": "deepseek-chat" }, { "id": "deepseek-reasoner" }] },
                { "id": "openai", "name": "OAI", "models": [{ "id": "gpt-4o" }] }
            ],
            "failures": [{ "id": "deepseek-official", "name": "DS", "message": "err" }]
        });
        let off = restrict_deep_seek_catalog(
            cat.clone(),
            json!([{ "id": "deepseek", "enabled": false, "models": [] }]),
        )
        .unwrap();
        assert_eq!(
            off["current"],
            json!({ "provider": "openai", "model": "gpt-4o" })
        );
        assert_eq!(off["groups"].as_array().unwrap().len(), 1);
        assert!(off["failures"].as_array().unwrap().is_empty());
        let on = restrict_deep_seek_catalog(cat, json!([{ "id": "deepseek", "enabled": true, "models": [{ "id": "deepseek-reasoner" }] }])).unwrap();
        assert_eq!(
            on["groups"][0]["models"],
            json!([{ "id": "deepseek-reasoner" }])
        );
    }
}
