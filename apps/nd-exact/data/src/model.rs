//! Internal domain records for the ND-DSH Exact data backend.
//!
//! These types mirror `apps/nd-exact/shapes.contract` 1:1 without depending on
//! the build-generated `shapes.rs`, allowing unit tests and domain modules to
//! stay decoupled from the Contract view compilation lifecycle.

/// Standard mutation result matching `shape NdReply`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub ok: bool,
    pub error: String,
    pub detail: String,
}

impl Reply {
    pub fn ok(detail: impl Into<String>) -> Self {
        Self {
            ok: true,
            error: String::new(),
            detail: detail.into(),
        }
    }

    pub fn err(error: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            ok: false,
            error: error.into(),
            detail: detail.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct CompanyRecord {
    pub id: String,
    pub name: String,
    pub mission: String,
    pub status: String,
    pub autonomy_level: f64,
}

#[derive(Debug, Clone)]
pub struct ProjectRecord {
    pub id: String,
    pub company_id: String,
    pub name: String,
    pub objective: String,
    pub status: String,
    pub workspace_path: String,
    pub progress: f64,
    pub branch: String,
}

#[derive(Debug, Clone)]
pub struct WorkspaceRecord {
    pub id: String,
    pub root: String,
    pub name: String,
    pub selected_by_user: bool,
    pub binding: String,
    pub company_id: String,
    pub company_name: String,
    pub project_id: String,
    pub project_name: String,
    pub branch: String,
}

#[derive(Debug, Clone)]
pub struct WorkspaceFileRecord {
    pub relative_path: String,
    pub name: String,
    pub language: String,
    pub content: String,
    pub truncated: bool,
    pub line_count: f64,
}

#[derive(Debug, Clone)]
pub struct WorkspaceEntryRecord {
    pub name: String,
    pub relative_path: String,
    pub kind: String,
    pub extension: String,
    pub size_label: String,
}

#[derive(Debug, Clone)]
pub struct HarnessStatusRecord {
    pub state: String,
    pub provider: String,
    pub model: String,
    pub runtime_version: String,
    pub api_key_present: bool,
    pub session_id: String,
}

#[derive(Debug, Clone)]
pub struct ChatSessionRecord {
    pub id: String,
    pub title: String,
    pub engine_id: String,
    pub model: String,
    pub project_id: String,
    pub project_name: String,
    pub running: bool,
    pub archived: bool,
    pub updated_label: String,
    pub preview: String,
}

#[derive(Debug, Clone)]
pub struct ChatMessageRecord {
    pub id: String,
    pub session_id: String,
    pub role: String,
    pub author: String,
    pub content: String,
    pub tool_name: String,
    pub tool_status: String,
    pub timestamp_label: String,
}

#[derive(Debug, Clone)]
pub struct RouterModelRecord {
    pub id: String,
    pub label: String,
    pub provider_id: String,
    pub provider_name: String,
    pub tier: String,
    pub available: bool,
}

#[derive(Debug, Clone)]
pub struct DiffLineRecord {
    pub kind: String,
    pub old_line: String,
    pub new_line: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct DiffDocumentRecord {
    pub relative_path: String,
    pub staged: bool,
    pub additions: f64,
    pub deletions: f64,
    pub lines: Vec<DiffLineRecord>,
}

#[derive(Debug, Clone)]
pub struct OrgTaskRecord {
    pub id: String,
    pub company_id: String,
    pub project_id: String,
    pub title: String,
    pub status: String,
    pub priority: String,
    pub assignee_name: String,
    pub assignee_kind: String,
    pub updated_label: String,
}

#[derive(Debug, Clone)]
pub struct OrgAgentRecord {
    pub id: String,
    pub company_id: String,
    pub name: String,
    pub role_title: String,
    pub engine_id: String,
    pub status: String,
    pub current_task: String,
}

#[derive(Debug, Clone)]
pub struct GitChangeRecord {
    pub path: String,
    pub status: String,
    pub staged: bool,
}

#[derive(Debug, Clone)]
pub struct GitRepoRecord {
    pub repo_root: String,
    pub branch: String,
    pub ahead: f64,
    pub behind: f64,
    pub changes: Vec<GitChangeRecord>,
    pub recent_commit: String,
    pub diffs: Vec<DiffDocumentRecord>,
}

#[derive(Debug, Clone)]
pub struct ExtensionRecord {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub kind: String,
    pub installed: bool,
    pub enabled: bool,
    pub has_web_view: bool,
}

#[derive(Debug, Clone)]
pub struct ProviderRouteRecord {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub base_url: String,
    pub enabled: bool,
    pub has_api_key: bool,
    pub status: String,
    pub latency_ms: f64,
}

#[derive(Debug, Clone)]
pub struct TokenSaverRecord {
    pub enabled: bool,
    pub mode: String,
    pub monthly_budget_usd: f64,
    pub estimated_saved_usd: f64,
    pub tokens_saved: f64,
    pub cache_hit_rate_pct: f64,
}

#[derive(Debug, Clone)]
pub struct HostBridgeRecord {
    pub id: String,
    pub title: String,
    pub surface_kind: String,
    pub status: String,
    pub detail: String,
    pub active_url: String,
}
