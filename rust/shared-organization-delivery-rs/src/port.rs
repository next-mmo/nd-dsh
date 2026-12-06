//! The Rust port of `src/shared/organization-delivery.ts`.

#![forbid(unsafe_code)]

use crate::js;
use serde_json::Value;

fn nil(v: &Value) -> bool {
    v.is_null() || js::is_undefined(v)
}

fn num(v: Option<&Value>) -> f64 {
    let Some(v) = v.filter(|x| !js::is_undefined(x)) else {
        return f64::NAN;
    };
    js::as_number(v).unwrap_or_else(|| match v {
        Value::Null => 0.0,
        Value::Bool(b) => f64::from(*b),
        Value::String(s) if s.trim().is_empty() => 0.0,
        Value::String(s) => s.trim().parse().unwrap_or(f64::NAN),
        Value::Array(a) if a.is_empty() => 0.0,
        _ => f64::NAN,
    })
}

/// Port of `taskInDeliveryScope` (`src/shared/organization-delivery.ts:6`).
pub fn task_in_delivery_scope(task: Value, project: Value) -> Result<bool, String> {
    if nil(&task) || nil(&project) {
        return Err("TypeError: null".into());
    }
    let same = task.get("projectId").filter(|v| !js::is_undefined(v))
        == project.get("id").filter(|v| !js::is_undefined(v));
    let dm = project.get("deliveryMilestoneId");
    let truthy = dm.is_some_and(|v| !nil(v) && v != false && v != "");
    Ok(same && (!truthy || task.get("milestoneId") == dm))
}

/// Port of `compareDeliveryTasks` (`src/shared/organization-delivery.ts:10`).
pub fn compare_delivery_tasks(a: Value, b: Value) -> Result<f64, String> {
    if nil(&a) || nil(&b) {
        return Err("TypeError: null".into());
    }
    let qv = |v: &Value| {
        if v.get("queueOrder").is_none_or(nil) {
            9_007_199_254_740_991.0
        } else {
            num(v.get("queueOrder"))
        }
    };
    let pv = |v: &Value| {
        ["low", "medium", "high", "critical"]
            .iter()
            .position(|&k| v.get("priority").is_some_and(|p| p == k))
            .map_or(f64::NAN, |i| i as f64)
    };
    for d in [
        qv(&a) - qv(&b),
        pv(&b) - pv(&a),
        num(a.get("createdAt")) - num(b.get("createdAt")),
    ] {
        if d != 0.0 && !d.is_nan() {
            return Ok(d);
        }
    }
    let ida = a
        .get("id")
        .and_then(Value::as_str)
        .ok_or("TypeError: localeCompare")?;
    let idb = match b.get("id").filter(|x| !js::is_undefined(x)) {
        None => "undefined".into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(_)) => String::new(),
        Some(v) if v.is_object() => "[object Object]".into(),
        Some(v) => v.to_string(),
    };
    let norm = |s: &str| s.replace('\u{FEFF}', "").to_lowercase();
    Ok(norm(ida).cmp(&norm(&idb)).then_with(|| ida.cmp(&idb)) as i8 as f64)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn works() {
        let a = serde_json::json!({"projectId":"p1","queueOrder":1});
        let b = serde_json::json!({"id":"p1","queueOrder":2});
        assert!(task_in_delivery_scope(a.clone(), b.clone()).unwrap());
        assert!(compare_delivery_tasks(a, b).unwrap() < 0.0);
    }
}
