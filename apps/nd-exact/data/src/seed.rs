//! Deterministic seed state for ND-DSH Exact (`apps/nd-exact`).
//!
//! Mirrors ND-DSH's real control-plane structure (`crates/nd-protocol`,
//! `crates/nd-runtime`, `crates/nd-router`, `crates/nd-agent`, and
//! `src/shared/*`) without touching host files or wall clocks, ensuring
//! identical behavior across Windows native and WebAssembly hosts.

use crate::model::*;

pub fn companies() -> Vec<CompanyRecord> {
    vec![
        CompanyRecord {
            id: "co-nd".into(),
            name: "ND Labs".into(),
            mission: "Governed local-first AI engineering across Electron, nd-core Rust sidecar, and Exact.".into(),
            status: "active".into(),
            autonomy_level: 2.0,
        },
        CompanyRecord {
            id: "co-studio".into(),
            name: "Freeform Studio".into(),
            mission: "Design-to-code workflows uniting ND Pencil (.op) canvases with live React and Contract targets.".into(),
            status: "active".into(),
            autonomy_level: 1.0,
        },
    ]
}

pub fn projects() -> Vec<ProjectRecord> {
    vec![
        ProjectRecord {
            id: "proj-nd-dsh".into(),
            company_id: "co-nd".into(),
            name: "nd-dsh".into(),
            objective: "Desktop control plane, governed browser platform, and Rust sidecar runtime.".into(),
            status: "active".into(),
            workspace_path: "/workspace/nd-dsh".into(),
            progress: 78.0,
            branch: "main".into(),
        },
        ProjectRecord {
            id: "proj-nd-core".into(),
            company_id: "co-nd".into(),
            name: "nd-core & Router".into(),
            objective: "Zero-duplication Rust runtime, MessagePack IPC, and multi-lane model router.".into(),
            status: "active".into(),
            workspace_path: "/workspace/nd-dsh/crates/nd-runtime".into(),
            progress: 91.0,
            branch: "feat/nd-exact-bridge".into(),
        },
        ProjectRecord {
            id: "proj-nd-pencil".into(),
            company_id: "co-studio".into(),
            name: "ND Pencil Canvas".into(),
            objective: "Sandboxed Freeform .op design editor bridged into project HTML/React/Contract source.".into(),
            status: "planning".into(),
            workspace_path: "/workspace/nd-dsh/vendor/openpencil".into(),
            progress: 45.0,
            branch: "pencil/sandbox-v2".into(),
        },
    ]
}

pub fn workspaces() -> Vec<WorkspaceRecord> {
    vec![
        WorkspaceRecord {
            id: "ws-nd-dsh".into(),
            root: "/workspace/nd-dsh".into(),
            name: "nd-dsh".into(),
            selected_by_user: true,
            binding: "project".into(),
            company_id: "co-nd".into(),
            company_name: "ND Labs".into(),
            project_id: "proj-nd-dsh".into(),
            project_name: "nd-dsh".into(),
            branch: "main".into(),
        },
        WorkspaceRecord {
            id: "ws-nd-exact".into(),
            root: "/workspace/nd-dsh/apps/nd-exact".into(),
            name: "nd-exact".into(),
            selected_by_user: true,
            binding: "project".into(),
            company_id: "co-nd".into(),
            company_name: "ND Labs".into(),
            project_id: "proj-nd-core".into(),
            project_name: "nd-core & Router".into(),
            branch: "feat/nd-exact-bridge".into(),
        },
        WorkspaceRecord {
            id: "ws-nd-home".into(),
            root: "/workspace/ND-Home".into(),
            name: "ND Home".into(),
            selected_by_user: true,
            binding: "standalone".into(),
            company_id: "co-nd".into(),
            company_name: "ND Labs".into(),
            project_id: "__personal__".into(),
            project_name: "Personal".into(),
            branch: "main".into(),
        },
    ]
}

pub fn workspace_files() -> Vec<WorkspaceFileRecord> {
    vec![
        file_rec(
            "AGENTS.md",
            "markdown",
            "# ND-DSH contributor guidance\n\n\
             - ND owns the product control plane: companies, projects, roles, agents, tasks, skills, memory, policies, provider routes, and coding-engine contracts.\n\
             - Keep DeepSeek Harness as an upstream-tracking runtime submodule/adapter.\n\
             - The embedded WebContentsView is the canonical browser.\n\
             - ND Pencil is ND's native Freeform design surface and product identity.\n\
             - Extension installation must use the injected nd-core snapshot service in production.\n",
        ),
        file_rec(
            "Cargo.toml",
            "toml",
            "[workspace]\n\
             members = [\n  \"crates/nd-protocol\",\n  \"crates/nd-runtime\",\n  \"crates/nd-router\",\n  \"crates/nd-agent\",\n]\n\
             exclude = [\"rust\", \"apps\"]\n",
        ),
        file_rec(
            "package.json",
            "json",
            "{\n  \"name\": \"nd-dsh\",\n  \"version\": \"0.9.4\",\n  \"type\": \"module\",\n  \"scripts\": {\n    \"dev\": \"electron-vite dev\",\n    \"build\": \"electron-vite build\",\n    \"verify\": \"pnpm typecheck && pnpm test\"\n  }\n}\n",
        ),
        file_rec(
            "crates/nd-protocol/src/wire.rs",
            "rust",
            "pub const PROTOCOL_VERSION: u16 = 1;\n\
             pub const MAX_FRAME_BYTES: usize = 8 * 1024 * 1024;\n\n\
             #[derive(Debug, Deserialize)]\n\
             #[serde(rename_all = \"camelCase\")]\n\
             pub struct RequestFrame {\n    pub version: u16,\n    pub kind: String,\n    pub id: String,\n    pub method: String,\n    pub deadline_ms: Option<u64>,\n    pub params: Value,\n}\n",
        ),
        file_rec(
            "crates/nd-runtime/src/workspace.rs",
            "rust",
            "//! Workspace-relative filesystem primitives.\n\
             //! Every entry point resolves through `resolve_existing_from_root`, so a path\n\
             //! escaping the active workspace root is rejected before any filesystem access.\n\n\
             const DEFAULT_MAX_READ: usize = 1024 * 1024;\n\
             const DEFAULT_MAX_LIST_ENTRIES: usize = 500;\n",
        ),
        file_rec(
            "crates/nd-runtime/src/git.rs",
            "rust",
            "pub fn cached_status(\n    params: GitQueryParams,\n    interrupt: &Interrupt,\n    cache: &ResponseCache,\n) -> Result<Value> {\n    let revision = crate::revision::workspace_revision(&params.cwd, RevisionScope::Worktree, interrupt)?;\n    Ok(serde_json::to_value(&status(params, interrupt)?)?)\n}\n",
        ),
        file_rec(
            "crates/nd-router/src/catalog.rs",
            "rust",
            "pub const KIND_OPENAI: &str = \"openai-compatible\";\n\
             pub const KIND_AI_STUDIO: &str = \"ai-studio\";\n\
             pub const KIND_POLLINATIONS: &str = \"pollinations\";\n\
             pub const KIND_OVH_KEPLER: &str = \"ovh-kepler\";\n\
             pub const KIND_KILO: &str = \"kilo-gateway\";\n\
             pub const KIND_CODEX_CLI: &str = \"codex-cli\";\n\
             pub const KIND_CHATGPT_WEB: &str = \"chatgpt-web\";\n\
             pub const KIND_GEMINI_WEB: &str = \"gemini-web\";\n",
        ),
        file_rec(
            "crates/nd-agent/src/session.rs",
            "rust",
            "pub struct Session {\n    pub id: String,\n    pub cwd: String,\n    pub title: String,\n    pub provider: Option<String>,\n    pub model: Option<String>,\n    pub messages: Vec<Message>,\n    pub sequence: u64,\n    pub running: bool,\n}\n",
        ),
        file_rec(
            "src/shared/contracts.ts",
            "typescript",
            "export type WorkspaceBinding = 'standalone' | 'project' | 'unlinked' | 'missing'\n\
             export type DshSurface = 'dsh' | 'workbench'\n\
             export type ThemeMode = 'system' | 'light' | 'dark'\n\n\
             export interface DesktopApi {\n  workspace: { state(): Promise<WorkspaceState> }\n  harness: { status(): Promise<HarnessStatus> }\n  git: { state(): Promise<GitStatusSnapshot> }\n}\n",
        ),
        file_rec(
            "src/shared/token-saver.ts",
            "typescript",
            "export type TokenSaverMode = 'off' | 'automatic' | 'advanced'\n\
             export type TokenSaverOptimizerId = 'nd-native' | 'rtk' | 'caveman'\n\n\
             export function defaultTokenSaverSettings(): TokenSaverSettings {\n  return { version: 1, ndEnabled: true, mode: 'automatic', externalEnabled: false, externalApps: {}, qualityProtection: true }\n}\n",
        ),
        file_rec(
            "src/renderer/src/App.tsx",
            "typescript",
            "export function App() {\n  // ND-DSH Desktop Shell: Explorer, ChatPanel, SourceControl, Router, and ND Pencil.\n  return null\n}\n",
        ),
        file_rec(
            "apps/nd-exact/app.contract",
            "contract",
            "// ND-DSH Exact Root Application\n// Unites Shell, ChatWorkspace, OpsWorkspace, and Rust DataSource (NDDSHApp).\n",
        ),
    ]
}

fn file_rec(relative_path: &str, language: &str, content: &str) -> WorkspaceFileRecord {
    let name = relative_path
        .rsplit('/')
        .next()
        .unwrap_or(relative_path)
        .to_string();
    let line_count = content.lines().count().max(1) as f64;
    WorkspaceFileRecord {
        relative_path: relative_path.into(),
        name,
        language: language.into(),
        content: content.into(),
        truncated: false,
        line_count,
    }
}

pub fn harness_status() -> HarnessStatusRecord {
    HarnessStatusRecord {
        state: "ready".into(),
        provider: "deepseek".into(),
        model: "deepseek-reasoner".into(),
        runtime_version: "v0.3.2".into(),
        api_key_present: true,
        session_id: "sess-nd-arch".into(),
    }
}

pub fn chat_sessions() -> Vec<ChatSessionRecord> {
    vec![
        ChatSessionRecord {
            id: "sess-nd-arch".into(),
            title: "Sidecar & Exact Data Seam".into(),
            engine_id: "nd-harness".into(),
            model: "deepseek-reasoner".into(),
            project_id: "proj-nd-dsh".into(),
            project_name: "nd-dsh".into(),
            running: false,
            archived: false,
            updated_label: "2m ago".into(),
            preview: "Mapped nd-protocol frames and workspace confinement rules.".into(),
        },
        ChatSessionRecord {
            id: "sess-router-lanes".into(),
            title: "Router Priority & Fallbacks".into(),
            engine_id: "nd-harness".into(),
            model: "claude-sonnet-4".into(),
            project_id: "proj-nd-core".into(),
            project_name: "nd-core & Router".into(),
            running: false,
            archived: false,
            updated_label: "14m ago".into(),
            preview: "Verified round-robin and priority combo routing across 4 lanes.".into(),
        },
        ChatSessionRecord {
            id: "sess-pencil-bridge".into(),
            title: "ND Pencil .op Export Spec".into(),
            engine_id: "codex-cli".into(),
            model: "gpt-5-codex".into(),
            project_id: "proj-nd-pencil".into(),
            project_name: "ND Pencil Canvas".into(),
            running: false,
            archived: false,
            updated_label: "1h ago".into(),
            preview: "Loopback MCP bridge constrains edits to active project.".into(),
        },
        ChatSessionRecord {
            id: "sess-personal-notes".into(),
            title: "Daily Research Scratchpad".into(),
            engine_id: "gemini-web".into(),
            model: "gemini-2.5-pro".into(),
            project_id: "__personal__".into(),
            project_name: "Personal".into(),
            running: false,
            archived: false,
            updated_label: "Yesterday".into(),
            preview: "Compare Exact Windows painted backend vs Electron WebContentsView.".into(),
        },
    ]
}

pub fn chat_messages() -> Vec<ChatMessageRecord> {
    vec![
        ChatMessageRecord {
            id: "msg-1".into(),
            session_id: "sess-nd-arch".into(),
            role: "user".into(),
            author: "You".into(),
            content: "Audit crates/nd-runtime/src/workspace.rs and verify how path confinement works before we expose it to Exact.".into(),
            tool_name: String::new(),
            tool_status: String::new(),
            timestamp_label: "10:12".into(),
        },
        ChatMessageRecord {
            id: "msg-2".into(),
            session_id: "sess-nd-arch".into(),
            role: "tool".into(),
            author: "nd_workspace_read".into(),
            content: "Read crates/nd-runtime/src/workspace.rs (870 lines) — verified canonical_root() + resolve_existing_from_root() symlink containment.".into(),
            tool_name: "nd_workspace_read".into(),
            tool_status: "completed".into(),
            timestamp_label: "10:12".into(),
        },
        ChatMessageRecord {
            id: "msg-3".into(),
            session_id: "sess-nd-arch".into(),
            role: "assistant".into(),
            author: "ND Native".into(),
            content: "Workspace access in nd-runtime rejects `..`, absolute paths, and escaping symlinks before opening any file descriptor, and caps reads at 1 MiB by default (4 MiB hard limit under MessagePack MAX_FRAME_BYTES). We mirror those exact relative-path normalization and truncation bounds in `NDDSHApp::read_workspace_file`.".into(),
            tool_name: String::new(),
            tool_status: String::new(),
            timestamp_label: "10:13".into(),
        },
        ChatMessageRecord {
            id: "msg-4".into(),
            session_id: "sess-router-lanes".into(),
            role: "user".into(),
            author: "You".into(),
            content: "Check which provider lanes are active in nd-router/src/catalog.rs.".into(),
            tool_name: String::new(),
            tool_status: String::new(),
            timestamp_label: "09:45".into(),
        },
        ChatMessageRecord {
            id: "msg-5".into(),
            session_id: "sess-router-lanes".into(),
            role: "assistant".into(),
            author: "DeepSeek Harness".into(),
            content: "HTTP lanes (`openai-compatible`, `ai-studio`, `pollinations`, `ovh-kepler`, `kilo-gateway`), CLI lanes (`codex-cli`, `claude-code-cli`, `zcode-cli`), and governed Web lanes (`chatgpt-web`, `gemini-web`) are registered. Antigravity inference routing stays retired per `catalog::ANTIGRAVITY_RETIRED`.".into(),
            tool_name: String::new(),
            tool_status: String::new(),
            timestamp_label: "09:46".into(),
        },
        ChatMessageRecord {
            id: "msg-6".into(),
            session_id: "sess-pencil-bridge".into(),
            role: "assistant".into(),
            author: "Codex CLI".into(),
            content: "ND Pencil child view is sandboxed with loopback origin token; `.op` stays a Freeform design artifact while code generation targets active project files.".into(),
            tool_name: String::new(),
            tool_status: String::new(),
            timestamp_label: "08:30".into(),
        },
        ChatMessageRecord {
            id: "msg-7".into(),
            session_id: "sess-personal-notes".into(),
            role: "assistant".into(),
            author: "Gemini Web".into(),
            content: "Ready in Personal workspace. Browser-hosted WebContentsView surfaces remain Electron-bridged when running outside desktop IPC.".into(),
            tool_name: String::new(),
            tool_status: String::new(),
            timestamp_label: "Yesterday".into(),
        },
    ]
}

pub fn router_models() -> Vec<RouterModelRecord> {
    vec![
        RouterModelRecord {
            id: "deepseek-reasoner".into(),
            label: "DeepSeek R1 (Reasoner)".into(),
            provider_id: "prov-deepseek".into(),
            provider_name: "DeepSeek API".into(),
            tier: "reasoning".into(),
            available: true,
        },
        RouterModelRecord {
            id: "deepseek-chat".into(),
            label: "DeepSeek V3 (Chat)".into(),
            provider_id: "prov-deepseek".into(),
            provider_name: "DeepSeek API".into(),
            tier: "fast".into(),
            available: true,
        },
        RouterModelRecord {
            id: "gemini-2.5-pro".into(),
            label: "Gemini 2.5 Pro".into(),
            provider_id: "prov-aistudio".into(),
            provider_name: "Google AI Studio".into(),
            tier: "reasoning".into(),
            available: true,
        },
        RouterModelRecord {
            id: "gpt-5-codex".into(),
            label: "GPT-5 Codex".into(),
            provider_id: "prov-codex".into(),
            provider_name: "Codex CLI".into(),
            tier: "coding".into(),
            available: true,
        },
        RouterModelRecord {
            id: "claude-sonnet-4".into(),
            label: "Claude Sonnet 4".into(),
            provider_id: "prov-kilo".into(),
            provider_name: "Kilo Gateway".into(),
            tier: "balanced".into(),
            available: true,
        },
        RouterModelRecord {
            id: "qwen3-coder-480b".into(),
            label: "Qwen3 Coder (OVH Kepler)".into(),
            provider_id: "prov-ovh".into(),
            provider_name: "OVH Kepler".into(),
            tier: "free-tier".into(),
            available: false,
        },
    ]
}

pub fn org_tasks() -> Vec<OrgTaskRecord> {
    vec![
        OrgTaskRecord {
            id: "task-101".into(),
            company_id: "co-nd".into(),
            project_id: "proj-nd-dsh".into(),
            title: "Bind Exact DataSource queries and mutations to NDDSHApp".into(),
            status: "in_progress".into(),
            priority: "critical".into(),
            assignee_name: "exact-rust-data".into(),
            assignee_kind: "agent".into(),
            updated_label: "Now".into(),
        },
        OrgTaskRecord {
            id: "task-102".into(),
            company_id: "co-nd".into(),
            project_id: "proj-nd-dsh".into(),
            title: "Verify MessagePack frame bounds against nd-protocol".into(),
            status: "review".into(),
            priority: "high".into(),
            assignee_name: "ND Core Reviewer".into(),
            assignee_kind: "agent".into(),
            updated_label: "10m ago".into(),
        },
        OrgTaskRecord {
            id: "task-103".into(),
            company_id: "co-nd".into(),
            project_id: "proj-nd-core".into(),
            title: "Wire Token Saver automatic compaction threshold (96k chars)".into(),
            status: "completed".into(),
            priority: "medium".into(),
            assignee_name: "Router Maintainer".into(),
            assignee_kind: "agent".into(),
            updated_label: "1h ago".into(),
        },
        OrgTaskRecord {
            id: "task-104".into(),
            company_id: "co-nd".into(),
            project_id: "proj-nd-dsh".into(),
            title: "Approve WebContentsView loopback CDP security check".into(),
            status: "ready".into(),
            priority: "high".into(),
            assignee_name: "Operator".into(),
            assignee_kind: "human".into(),
            updated_label: "2h ago".into(),
        },
        OrgTaskRecord {
            id: "task-105".into(),
            company_id: "co-studio".into(),
            project_id: "proj-nd-pencil".into(),
            title: "Sync ND Pencil design tokens with app.forma".into(),
            status: "backlog".into(),
            priority: "medium".into(),
            assignee_name: "Design Agent".into(),
            assignee_kind: "agent".into(),
            updated_label: "3h ago".into(),
        },
    ]
}

pub fn org_agents() -> Vec<OrgAgentRecord> {
    vec![
        OrgAgentRecord {
            id: "agent-arch".into(),
            company_id: "co-nd".into(),
            name: "ND Architect".into(),
            role_title: "Systems & Rust Sidecar Lead".into(),
            engine_id: "nd-native".into(),
            status: "working".into(),
            current_task: "Bind Exact DataSource queries and mutations to NDDSHApp".into(),
        },
        OrgAgentRecord {
            id: "agent-rev".into(),
            company_id: "co-nd".into(),
            name: "ND Core Reviewer".into(),
            role_title: "Security & Protocol Verifier".into(),
            engine_id: "codex-cli".into(),
            status: "reviewing".into(),
            current_task: "Verify MessagePack frame bounds against nd-protocol".into(),
        },
        OrgAgentRecord {
            id: "agent-router".into(),
            company_id: "co-nd".into(),
            name: "Router Maintainer".into(),
            role_title: "Provider & Token Saver Engineer".into(),
            engine_id: "nd-harness".into(),
            status: "idle".into(),
            current_task: String::new(),
        },
        OrgAgentRecord {
            id: "agent-design".into(),
            company_id: "co-studio".into(),
            name: "Design Agent".into(),
            role_title: "ND Pencil Freeform Specialist".into(),
            engine_id: "nd-native".into(),
            status: "idle".into(),
            current_task: "Sync ND Pencil design tokens with app.forma".into(),
        },
    ]
}

pub fn git_repo() -> GitRepoRecord {
    GitRepoRecord {
        repo_root: "/workspace/nd-dsh".into(),
        branch: "main".into(),
        ahead: 2.0,
        behind: 0.0,
        recent_commit: "a48f19c feat(nd-exact): scaffold Contract shell and Rust data seam".into(),
        changes: vec![
            GitChangeRecord {
                path: "crates/nd-runtime/src/workspace.rs".into(),
                status: "M".into(),
                staged: true,
            },
            GitChangeRecord {
                path: "crates/nd-router/src/catalog.rs".into(),
                status: "M".into(),
                staged: false,
            },
            GitChangeRecord {
                path: "src/shared/token-saver.ts".into(),
                status: "M".into(),
                staged: false,
            },
            GitChangeRecord {
                path: "apps/nd-exact/shapes.contract".into(),
                status: "A".into(),
                staged: true,
            },
        ],
        diffs: vec![
            DiffDocumentRecord {
                relative_path: "crates/nd-runtime/src/workspace.rs".into(),
                staged: true,
                additions: 4.0,
                deletions: 1.0,
                lines: vec![
                    DiffLineRecord {
                        kind: "hunk".into(),
                        old_line: "@@".into(),
                        new_line: "@@".into(),
                        text: "@@ -18,5 +18,8 @@ impl WorkspaceReader".into(),
                    },
                    DiffLineRecord {
                        kind: "context".into(),
                        old_line: "18".into(),
                        new_line: "18".into(),
                        text: "const DEFAULT_MAX_READ: usize = 1024 * 1024;".into(),
                    },
                    DiffLineRecord {
                        kind: "del".into(),
                        old_line: "19".into(),
                        new_line: "".into(),
                        text: "const DEFAULT_MAX_LIST_ENTRIES: usize = 250;".into(),
                    },
                    DiffLineRecord {
                        kind: "add".into(),
                        old_line: "".into(),
                        new_line: "19".into(),
                        text: "const DEFAULT_MAX_LIST_ENTRIES: usize = 500;".into(),
                    },
                    DiffLineRecord {
                        kind: "add".into(),
                        old_line: "".into(),
                        new_line: "20".into(),
                        text: "const HARD_MAX_LIST_ENTRIES: usize = 4096;".into(),
                    },
                    DiffLineRecord {
                        kind: "add".into(),
                        old_line: "".into(),
                        new_line: "21".into(),
                        text: "// Enforces canonical root confinement on all Exact and IPC reads."
                            .into(),
                    },
                ],
            },
            DiffDocumentRecord {
                relative_path: "crates/nd-router/src/catalog.rs".into(),
                staged: false,
                additions: 3.0,
                deletions: 1.0,
                lines: vec![
                    DiffLineRecord {
                        kind: "hunk".into(),
                        old_line: "@@".into(),
                        new_line: "@@".into(),
                        text: "@@ -8,4 +8,6 @@ pub const KIND_FREE_GEMINI_API".into(),
                    },
                    DiffLineRecord {
                        kind: "context".into(),
                        old_line: "8".into(),
                        new_line: "8".into(),
                        text: "pub const KIND_KILO: &str = \"kilo-gateway\";".into(),
                    },
                    DiffLineRecord {
                        kind: "del".into(),
                        old_line: "9".into(),
                        new_line: "".into(),
                        text: "// Legacy antigravity route active".into(),
                    },
                    DiffLineRecord {
                        kind: "add".into(),
                        old_line: "".into(),
                        new_line: "9".into(),
                        text:
                            "pub const ANTIGRAVITY_RETIRED: &str = \"Use Antigravity in ND Chat.\";"
                                .into(),
                    },
                    DiffLineRecord {
                        kind: "add".into(),
                        old_line: "".into(),
                        new_line: "10".into(),
                        text: "pub const KIND_EDGE_TTS: &str = \"edge-tts\";".into(),
                    },
                ],
            },
            DiffDocumentRecord {
                relative_path: "src/shared/token-saver.ts".into(),
                staged: false,
                additions: 2.0,
                deletions: 1.0,
                lines: vec![
                    DiffLineRecord {
                        kind: "hunk".into(),
                        old_line: "@@".into(),
                        new_line: "@@".into(),
                        text: "@@ -108,4 +108,5 @@ export function defaultTokenSaverSettings()"
                            .into(),
                    },
                    DiffLineRecord {
                        kind: "del".into(),
                        old_line: "111".into(),
                        new_line: "".into(),
                        text: "    mode: 'off',".into(),
                    },
                    DiffLineRecord {
                        kind: "add".into(),
                        old_line: "".into(),
                        new_line: "111".into(),
                        text: "    mode: 'automatic',".into(),
                    },
                    DiffLineRecord {
                        kind: "add".into(),
                        old_line: "".into(),
                        new_line: "112".into(),
                        text: "    qualityProtection: true,".into(),
                    },
                ],
            },
            DiffDocumentRecord {
                relative_path: "apps/nd-exact/shapes.contract".into(),
                staged: true,
                additions: 5.0,
                deletions: 0.0,
                lines: vec![
                    DiffLineRecord {
                        kind: "hunk".into(),
                        old_line: "@@".into(),
                        new_line: "@@".into(),
                        text: "@@ -0,0 +1,5 @@".into(),
                    },
                    DiffLineRecord {
                        kind: "add".into(),
                        old_line: "".into(),
                        new_line: "1".into(),
                        text: "// Shared Contract shapes for ND-DSH Exact (`apps/nd-exact`)."
                            .into(),
                    },
                    DiffLineRecord {
                        kind: "add".into(),
                        old_line: "".into(),
                        new_line: "2".into(),
                        text: "shape NdReply".into(),
                    },
                ],
            },
        ],
    }
}

pub fn extensions() -> Vec<ExtensionRecord> {
    vec![
        ExtensionRecord {
            id: "nd.daily-essentials".into(),
            name: "Daily Essentials".into(),
            description:
                "Notes, screen capture, clipboard, and quick web actions for every context.".into(),
            version: "1.0.0".into(),
            kind: "tools".into(),
            installed: true,
            enabled: true,
            has_web_view: false,
        },
        ExtensionRecord {
            id: "nd.project-workflow".into(),
            name: "Project Workflow".into(),
            description: "Project-scoped commands, QA suites, and Git checkpoint triggers.".into(),
            version: "1.2.0".into(),
            kind: "ai".into(),
            installed: true,
            enabled: true,
            has_web_view: false,
        },
        ExtensionRecord {
            id: "nd.wallpaper-manager".into(),
            name: "Wallpaper Manager".into(),
            description:
                "Governed OS wallpaper switching with a Discovery surface for remote image links."
                    .into(),
            version: "1.5.0".into(),
            kind: "system".into(),
            installed: true,
            enabled: false,
            has_web_view: true,
        },
        ExtensionRecord {
            id: "nd.security".into(),
            name: "ND Security & Prompt Shield".into(),
            description:
                "Inspect project trust, release signatures, and mask sensitive tokens in prompts."
                    .into(),
            version: "1.1.0".into(),
            kind: "system".into(),
            installed: true,
            enabled: true,
            has_web_view: false,
        },
        ExtensionRecord {
            id: "nd.openspec-hub".into(),
            name: "OpenSpec Hub".into(),
            description:
                "Browse and validate OpenAPI/OpenSpec specifications with interactive preview."
                    .into(),
            version: "0.9.0".into(),
            kind: "gateway-api".into(),
            installed: false,
            enabled: false,
            has_web_view: true,
        },
    ]
}

pub fn providers() -> Vec<ProviderRouteRecord> {
    vec![
        ProviderRouteRecord {
            id: "prov-deepseek".into(),
            name: "DeepSeek API".into(),
            kind: "openai-compatible".into(),
            base_url: "https://api.deepseek.com".into(),
            enabled: true,
            has_api_key: true,
            status: "ok".into(),
            latency_ms: 142.0,
        },
        ProviderRouteRecord {
            id: "prov-aistudio".into(),
            name: "Google AI Studio".into(),
            kind: "ai-studio".into(),
            base_url: "https://generativelanguage.googleapis.com".into(),
            enabled: true,
            has_api_key: true,
            status: "ok".into(),
            latency_ms: 118.0,
        },
        ProviderRouteRecord {
            id: "prov-kilo".into(),
            name: "Kilo Gateway".into(),
            kind: "kilo-gateway".into(),
            base_url: "https://api.kilo.ai/v1".into(),
            enabled: true,
            has_api_key: true,
            status: "ok".into(),
            latency_ms: 195.0,
        },
        ProviderRouteRecord {
            id: "prov-codex".into(),
            name: "Codex CLI".into(),
            kind: "codex-cli".into(),
            base_url: "local://codex-cli".into(),
            enabled: true,
            has_api_key: false,
            status: "ok".into(),
            latency_ms: 38.0,
        },
        ProviderRouteRecord {
            id: "prov-ovh".into(),
            name: "OVH Kepler".into(),
            kind: "ovh-kepler".into(),
            base_url: "https://oai.endpoints.kepler.ai.cloud.ovh.net/v1".into(),
            enabled: false,
            has_api_key: false,
            status: "idle".into(),
            latency_ms: 0.0,
        },
    ]
}

pub fn token_saver() -> TokenSaverRecord {
    TokenSaverRecord {
        enabled: true,
        mode: "automatic".into(),
        monthly_budget_usd: 25.0,
        estimated_saved_usd: 14.80,
        tokens_saved: 412_500.0,
        cache_hit_rate_pct: 68.0,
    }
}

pub fn host_bridges() -> Vec<HostBridgeRecord> {
    vec![
        HostBridgeRecord {
            id: "bridge-browser".into(),
            title: "Embedded BrowserPane (WebContentsView)".into(),
            surface_kind: "electron-webview".into(),
            status: "host-bridged".into(),
            detail: "Canonical loopback-CDP browser surface hosted by Electron main process; Exact displays governed status and active URL.".into(),
            active_url: "http://127.0.0.1:3000/".into(),
        },
        HostBridgeRecord {
            id: "bridge-pencil".into(),
            title: "ND Pencil Freeform Surface (.op)".into(),
            surface_kind: "nd-pencil-sandbox".into(),
            status: "host-bridged".into(),
            detail: "Sandboxed Freeform design surface bridged via loopback MCP; upstream collaboration and cloud auth blocked by policy.".into(),
            active_url: "http://127.0.0.1:4173/nd-pencil".into(),
        },
        HostBridgeRecord {
            id: "bridge-harness".into(),
            title: "DeepSeek Harness Gateway".into(),
            surface_kind: "dsh-runtime".into(),
            status: "ready".into(),
            detail: "Upstream-tracking runtime adapter serving session events and permission modes.".into(),
            active_url: "http://127.0.0.1:4096".into(),
        },
        HostBridgeRecord {
            id: "bridge-nd-core".into(),
            title: "nd-core Rust Sidecar".into(),
            surface_kind: "msgpack-stdio".into(),
            status: "connected".into(),
            detail: "Protocol v1 (8 MiB max frame) handling workspace reads, git checkpoints, and extension snapshots.".into(),
            active_url: "stdio://nd-core/v1".into(),
        },
    ]
}
