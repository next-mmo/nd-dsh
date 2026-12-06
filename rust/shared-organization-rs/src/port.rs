//! The Rust port of `src/shared/organization.ts`.

#![forbid(unsafe_code)]

use serde_json::{Value, json};

fn default_capabilities_for_role(role: &str) -> &'static [&'static str] {
    match role {
        "owner" | "admin" => &[
            "company.admin",
            "project.manage",
            "task.create",
            "task.assign",
            "task.execute",
            "review.approve",
            "content.write",
            "content.read",
        ],
        "pm" => &[
            "project.manage",
            "task.create",
            "task.assign",
            "task.execute",
            "review.approve",
            "content.write",
            "content.read",
        ],
        "reviewer" => &["review.approve", "content.write", "content.read"],
        "guest" => &["content.read"],
        _ => &["task.create", "content.write", "content.read"],
    }
}

fn resolve_capability_list(member: &Value, project_id: Option<&str>) -> Result<Vec<Value>, String> {
    if member.is_null() || crate::js::is_undefined(member) {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'accessRole')".to_string(),
        );
    }
    let Some(obj) = member.as_object() else {
        return Ok(default_capabilities_for_role("contributor")
            .iter()
            .map(|s| json!(s))
            .collect());
    };

    let mut role: String = match obj.get("accessRole") {
        None | Some(Value::Null) => "contributor".to_string(),
        Some(v) if crate::js::is_undefined(v) => "contributor".to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    };

    if let Some(pid) = project_id.filter(|s| !s.is_empty())
        && let Some(grants) = obj.get("projectGrants").and_then(Value::as_array)
        && !grants.is_empty()
    {
        for grant in grants {
            let Some(g) = grant.as_object() else {
                return Err(
                    "TypeError: Cannot read properties of null (reading 'projectId')".to_string(),
                );
            };
            if g.get("projectId").and_then(Value::as_str) == Some(pid) {
                role = match g.get("role") {
                    None | Some(Value::Null) => String::new(),
                    Some(v) if crate::js::is_undefined(v) => String::new(),
                    Some(Value::String(s)) => s.clone(),
                    Some(other) => other.to_string(),
                };
                break;
            }
        }
    }

    let mut caps: Vec<Value> = default_capabilities_for_role(&role)
        .iter()
        .map(|s| json!(s))
        .collect();

    if let Some(extra) = obj.get("capabilities")
        && !extra.is_null()
        && !crate::js::is_undefined(extra)
    {
        let arr = extra
            .as_array()
            .ok_or_else(|| "TypeError: member.capabilities is not iterable".to_string())?;
        for cap in arr {
            if !caps.contains(cap) {
                caps.push(cap.clone());
            }
        }
    }

    Ok(caps)
}

/// Port of `resolveMemberCapabilities` (`src/shared/organization.ts:55`).
pub fn resolve_member_capabilities(
    member: Value,
    project_id: Option<String>,
) -> Result<Value, String> {
    let caps = resolve_capability_list(&member, project_id.as_deref())?;
    Ok(json!({ "$set": caps }))
}

/// Port of `hasMemberCapability` (`src/shared/organization.ts:69`).
pub fn has_member_capability(
    member: Value,
    capability: String,
    project_id: Option<String>,
) -> Result<bool, String> {
    let caps = resolve_capability_list(&member, project_id.as_deref())?;
    Ok(caps.iter().any(|v| v.as_str() == Some(capability.as_str())))
}

/// Port of `isPersonalProject` (`src/shared/organization.ts:143`).
pub fn is_personal_project(project_id: Option<String>) -> Result<bool, String> {
    Ok(project_id.as_deref() == Some("personal"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_role_grants_and_personal_project() {
        let member = json!({
            "id": "m1",
            "companyId": "c1",
            "displayName": "Alice",
            "status": "active",
            "accessRole": "guest",
            "projectGrants": [{ "projectId": "p1", "role": "reviewer" }],
            "capabilities": ["task.create"]
        });
        assert!(
            has_member_capability(member.clone(), "review.approve".into(), Some("p1".into()))
                .unwrap()
        );
        assert!(has_member_capability(member, "task.create".into(), None).unwrap());
        assert!(is_personal_project(Some("personal".into())).unwrap());
        assert!(!is_personal_project(None).unwrap());
    }
}
