//! Read-only compatibility for historical Antigravity Router usage.
use crate::RouterState;
use crate::types::{
    AGY_USAGE_FILE, CreateAgyApprovalInput, RouterError, SetAgyEnabledInput, SetAgyPolicyInput,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::io::BufRead;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AgyUsageLine {
    ts_ms: u64,
    #[serde(default)]
    category: Option<String>,
    provider: String,
    model: String,
    ok: bool,
    status: u16,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    block_code: Option<String>,
    #[serde(default)]
    prompt_tokens: u64,
    #[serde(default)]
    completion_tokens: u64,
    #[serde(default)]
    class: Option<String>,
}

impl RouterState {
    pub fn agy_view(&self) -> Value {
        let guard = self.store.lock().unwrap_or_else(|error| error.into_inner());
        let agy = &guard.agy;
        json!({
            "policy": agy.policy,
            "locked": true,
            "lockReason": crate::catalog::ANTIGRAVITY_RETIRED,
            "window": {
                "startMs": agy.window_start_ms,
                "jobs": agy.window_jobs,
                "limit": agy.policy.max_jobs_per_hour,
            },
            "day": {
                "startMs": agy.day_start_ms,
                "jobs": agy.day_jobs,
                "jobsLimit": agy.policy.max_jobs_per_day,
                "tokens": agy.day_tokens,
                "tokensLimit": agy.policy.max_tokens_per_day,
            },
            "pendingApprovals": 0,
        })
    }

    pub fn set_agy_policy(&self, _input: SetAgyPolicyInput) -> Result<Value, RouterError> {
        Err(RouterError::bad_request(
            crate::catalog::ANTIGRAVITY_RETIRED,
        ))
    }

    pub fn set_agy_enabled(&self, _input: SetAgyEnabledInput) -> Result<Value, RouterError> {
        Err(RouterError::bad_request(
            crate::catalog::ANTIGRAVITY_RETIRED,
        ))
    }

    pub fn create_agy_approval(
        &self,
        _input: CreateAgyApprovalInput,
    ) -> Result<Value, RouterError> {
        Err(RouterError::bad_request(
            crate::catalog::ANTIGRAVITY_RETIRED,
        ))
    }

    pub fn agy_usage_summary(&self) -> Value {
        let view = self.agy_view();
        let path = self.data_dir.join(AGY_USAGE_FILE);
        let mut total = 0u64;
        let mut ok = 0u64;
        let mut failed = 0u64;
        let mut by_category: std::collections::HashMap<String, u64> =
            std::collections::HashMap::new();
        let mut recent: Vec<Value> = Vec::new();
        if let Ok(file) = std::fs::File::open(&path) {
            for line in std::io::BufReader::new(file).lines().map_while(Result::ok) {
                let Ok(entry) = serde_json::from_str::<AgyUsageLine>(&line) else {
                    continue;
                };
                total += 1;
                if entry.ok {
                    ok += 1;
                } else {
                    failed += 1;
                }
                if let Some(ref category) = entry.category {
                    *by_category.entry(category.clone()).or_insert(0) += 1;
                }
                recent.push(json!({
                    "tsMs": entry.ts_ms,
                    "category": entry.category,
                    "provider": entry.provider,
                    "model": entry.model,
                    "ok": entry.ok,
                    "status": entry.status,
                    "error": entry.error,
                    "blockCode": entry.block_code,
                    "promptTokens": entry.prompt_tokens,
                    "completionTokens": entry.completion_tokens,
                    "class": entry.class,
                }));
                if recent.len() > 10 {
                    recent.remove(0);
                }
            }
        }
        json!({
            "state": view,
            "summary": {
                "total": total,
                "ok": ok,
                "failed": failed,
                "byCategory": by_category,
            },
            "recent": recent,
        })
    }
}
