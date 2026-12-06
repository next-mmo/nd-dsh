//! In-memory state machine and deterministic handlers for ND-DSH Exact.
//!
//! All state transitions are pure, bounded, deterministic, and portable across
//! native Windows and `wasm32-unknown-unknown` hosts.

use crate::model::*;
use crate::seed;

const DEFAULT_MAX_FILE_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone)]
pub struct ShellSnapshotData {
    pub workspace_profile: String,
    pub coding_surface: String,
    pub theme_mode: String,
    pub active_company_id: String,
    pub active_project_id: String,
    pub needs_you_count: f64,
    pub workspace: WorkspaceRecord,
    pub saved_workspaces: Vec<WorkspaceRecord>,
    pub companies: Vec<CompanySummaryData>,
    pub projects: Vec<ProjectRecord>,
    pub harness: HarnessStatusRecord,
}

#[derive(Debug, Clone)]
pub struct CompanySummaryData {
    pub id: String,
    pub name: String,
    pub mission: String,
    pub status: String,
    pub autonomy_level: f64,
    pub project_count: f64,
    pub task_count: f64,
    pub agent_count: f64,
}

#[derive(Debug, Clone)]
pub struct ChatSnapshotData {
    pub active_session_id: String,
    pub selected_engine_id: String,
    pub selected_model_id: String,
    pub permission_mode: String,
    pub sessions: Vec<ChatSessionRecord>,
    pub messages: Vec<ChatMessageRecord>,
    pub models: Vec<RouterModelRecord>,
    pub active_diff: Option<DiffDocumentRecord>,
}

#[derive(Debug, Clone)]
pub struct OrgSnapshotData {
    pub company_name: String,
    pub company_mission: String,
    pub tasks: Vec<OrgTaskRecord>,
    pub agents: Vec<OrgAgentRecord>,
    pub active_runs: f64,
    pub completed_tasks: f64,
}

#[derive(Debug, Clone)]
pub struct OpsSnapshotData {
    pub org: OrgSnapshotData,
    pub git: GitRepoRecord,
    pub extensions: Vec<ExtensionRecord>,
    pub providers: Vec<ProviderRouteRecord>,
    pub token_saver: TokenSaverRecord,
    pub host_bridges: Vec<HostBridgeRecord>,
}

#[derive(Debug, Clone)]
pub struct NdDshState {
    pub workspace_profile: String,
    pub coding_surface: String,
    pub theme_mode: String,
    pub active_company_id: String,
    pub active_project_id: String,
    pub active_workspace_id: String,
    pub active_session_id: String,
    pub selected_engine_id: String,
    pub selected_model_id: String,
    pub permission_mode: String,
    pub active_diff_path: Option<(String, bool)>,
    pub companies: Vec<CompanyRecord>,
    pub projects: Vec<ProjectRecord>,
    pub saved_workspaces: Vec<WorkspaceRecord>,
    pub files: Vec<WorkspaceFileRecord>,
    pub harness: HarnessStatusRecord,
    pub sessions: Vec<ChatSessionRecord>,
    pub messages: Vec<ChatMessageRecord>,
    pub models: Vec<RouterModelRecord>,
    pub tasks: Vec<OrgTaskRecord>,
    pub agents: Vec<OrgAgentRecord>,
    pub git: GitRepoRecord,
    pub extensions: Vec<ExtensionRecord>,
    pub providers: Vec<ProviderRouteRecord>,
    pub token_saver: TokenSaverRecord,
    pub host_bridges: Vec<HostBridgeRecord>,
    seq: u64,
}

impl Default for NdDshState {
    fn default() -> Self {
        Self {
            workspace_profile: "coding".into(),
            coding_surface: "workbench".into(),
            theme_mode: "system".into(),
            active_company_id: "co-nd".into(),
            active_project_id: "proj-nd-dsh".into(),
            active_workspace_id: "ws-nd-dsh".into(),
            active_session_id: "sess-nd-arch".into(),
            selected_engine_id: "nd-harness".into(),
            selected_model_id: "deepseek-reasoner".into(),
            permission_mode: "workspace-write".into(),
            active_diff_path: None,
            companies: seed::companies(),
            projects: seed::projects(),
            saved_workspaces: seed::workspaces(),
            files: seed::workspace_files(),
            harness: seed::harness_status(),
            sessions: seed::chat_sessions(),
            messages: seed::chat_messages(),
            models: seed::router_models(),
            tasks: seed::org_tasks(),
            agents: seed::org_agents(),
            git: seed::git_repo(),
            extensions: seed::extensions(),
            providers: seed::providers(),
            token_saver: seed::token_saver(),
            host_bridges: seed::host_bridges(),
            seq: 100,
        }
    }
}

impl NdDshState {
    fn next_seq(&mut self) -> u64 {
        self.seq += 1;
        self.seq
    }

    fn active_workspace(&self) -> WorkspaceRecord {
        self.saved_workspaces
            .iter()
            .find(|w| w.id == self.active_workspace_id)
            .cloned()
            .or_else(|| self.saved_workspaces.first().cloned())
            .unwrap_or_else(|| WorkspaceRecord {
                id: "ws-default".into(),
                root: "/workspace/nd-dsh".into(),
                name: "nd-dsh".into(),
                selected_by_user: false,
                binding: "unlinked".into(),
                company_id: self.active_company_id.clone(),
                company_name: self.company_name(&self.active_company_id),
                project_id: self.active_project_id.clone(),
                project_name: self.project_name(&self.active_project_id),
                branch: self.git.branch.clone(),
            })
    }

    fn project_name(&self, project_id: &str) -> String {
        if project_id == "__personal__" {
            return "Personal".into();
        }
        self.projects
            .iter()
            .find(|p| p.id == project_id)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| "Personal".into())
    }

    fn company_name(&self, company_id: &str) -> String {
        self.companies
            .iter()
            .find(|c| c.id == company_id)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "ND Labs".into())
    }

    pub fn shell_snapshot(&self) -> ShellSnapshotData {
        let needs_you_count = self
            .tasks
            .iter()
            .filter(|t| t.status == "review" || t.status == "blocked" || t.assignee_kind == "human")
            .count() as f64;

        let companies = self
            .companies
            .iter()
            .map(|c| CompanySummaryData {
                id: c.id.clone(),
                name: c.name.clone(),
                mission: c.mission.clone(),
                status: c.status.clone(),
                autonomy_level: c.autonomy_level,
                project_count: self
                    .projects
                    .iter()
                    .filter(|p| p.company_id == c.id)
                    .count() as f64,
                task_count: self.tasks.iter().filter(|t| t.company_id == c.id).count() as f64,
                agent_count: self.agents.iter().filter(|a| a.company_id == c.id).count() as f64,
            })
            .collect();

        ShellSnapshotData {
            workspace_profile: self.workspace_profile.clone(),
            coding_surface: self.coding_surface.clone(),
            theme_mode: self.theme_mode.clone(),
            active_company_id: self.active_company_id.clone(),
            active_project_id: self.active_project_id.clone(),
            needs_you_count,
            workspace: self.active_workspace(),
            saved_workspaces: self.saved_workspaces.clone(),
            companies,
            projects: self.projects.clone(),
            harness: self.harness.clone(),
        }
    }

    pub fn workspace_entries(&self, dir: &str) -> Vec<WorkspaceEntryRecord> {
        let Some(prefix) = normalize_rel_dir(dir) else {
            return Vec::new();
        };

        let mut dirs = std::collections::BTreeSet::<String>::new();
        let mut files = Vec::<WorkspaceEntryRecord>::new();

        for file in &self.files {
            let rest = if prefix.is_empty() {
                file.relative_path.as_str()
            } else {
                let with_slash = format!("{prefix}/");
                let Some(stripped) = file.relative_path.strip_prefix(&with_slash) else {
                    continue;
                };
                stripped
            };

            if let Some((child_dir, _)) = rest.split_once('/') {
                dirs.insert(child_dir.to_string());
            } else if !rest.is_empty() {
                let ext = rest
                    .rsplit_once('.')
                    .map(|(_, e)| e.to_ascii_lowercase())
                    .unwrap_or_default();
                let bytes = file.content.len();
                let size_label = if bytes >= 1024 {
                    format!("{:.1} KB", bytes as f64 / 1024.0)
                } else {
                    format!("{bytes} B")
                };
                files.push(WorkspaceEntryRecord {
                    name: rest.to_string(),
                    relative_path: file.relative_path.clone(),
                    kind: "file".into(),
                    extension: ext,
                    size_label,
                });
            }
        }

        let mut out: Vec<WorkspaceEntryRecord> = dirs
            .into_iter()
            .map(|name| {
                let relative_path = if prefix.is_empty() {
                    name.clone()
                } else {
                    format!("{prefix}/{name}")
                };
                WorkspaceEntryRecord {
                    name,
                    relative_path,
                    kind: "directory".into(),
                    extension: String::new(),
                    size_label: "dir".into(),
                }
            })
            .collect();

        files.sort_by_key(|f| f.name.to_ascii_lowercase());
        out.extend(files);
        out
    }

    pub fn workspace_search(&self, query: &str) -> Vec<WorkspaceEntryRecord> {
        let needle = query.trim().to_ascii_lowercase();
        let mut matches: Vec<WorkspaceEntryRecord> = self
            .files
            .iter()
            .filter(|f| {
                needle.is_empty()
                    || f.relative_path.to_ascii_lowercase().contains(&needle)
                    || f.name.to_ascii_lowercase().contains(&needle)
            })
            .take(50)
            .map(|f| {
                let ext = f
                    .name
                    .rsplit_once('.')
                    .map(|(_, e)| e.to_ascii_lowercase())
                    .unwrap_or_default();
                WorkspaceEntryRecord {
                    name: f.name.clone(),
                    relative_path: f.relative_path.clone(),
                    kind: "file".into(),
                    extension: ext,
                    size_label: format!("{} B", f.content.len()),
                }
            })
            .collect();
        matches.sort_by_key(|m| m.relative_path.to_ascii_lowercase());
        matches
    }

    pub fn read_workspace_file(&self, relative_path: &str) -> WorkspaceFileRecord {
        let trimmed = relative_path.trim();
        if trimmed.is_empty() {
            return WorkspaceFileRecord {
                relative_path: String::new(),
                name: "No file selected".into(),
                language: "plaintext".into(),
                content: String::new(),
                truncated: false,
                line_count: 0.0,
            };
        }

        let Some(clean) = normalize_rel_path(trimmed) else {
            return WorkspaceFileRecord {
                relative_path: trimmed.into(),
                name: "Blocked path".into(),
                language: "plaintext".into(),
                content:
                    "Path rejected: workspace reads must stay inside the active workspace root."
                        .into(),
                truncated: false,
                line_count: 1.0,
            };
        };

        if let Some(found) = self.files.iter().find(|f| f.relative_path == clean) {
            let mut copy = found.clone();
            if copy.content.len() > DEFAULT_MAX_FILE_BYTES {
                let mut end = DEFAULT_MAX_FILE_BYTES;
                while !copy.content.is_char_boundary(end) && end > 0 {
                    end -= 1;
                }
                copy.content.truncate(end);
                copy.truncated = true;
                copy.line_count = copy.content.lines().count() as f64;
            }
            return copy;
        }

        WorkspaceFileRecord {
            relative_path: clean.clone(),
            name: clean.rsplit('/').next().unwrap_or(&clean).into(),
            language: "plaintext".into(),
            content: format!("File `{clean}` not found in workspace."),
            truncated: false,
            line_count: 1.0,
        }
    }

    pub fn chat_snapshot(&self, project_id: &str, session_id: &str) -> ChatSnapshotData {
        let resolved_session =
            if !session_id.trim().is_empty() && self.sessions.iter().any(|s| s.id == session_id) {
                session_id.to_string()
            } else if !project_id.trim().is_empty() {
                self.sessions
                    .iter()
                    .find(|s| {
                        s.id == self.active_session_id && s.project_id == project_id && !s.archived
                    })
                    .or_else(|| {
                        self.sessions
                            .iter()
                            .find(|s| s.project_id == project_id && !s.archived)
                    })
                    .map(|s| s.id.clone())
                    .unwrap_or_else(|| self.active_session_id.clone())
            } else {
                self.active_session_id.clone()
            };

        let sessions: Vec<ChatSessionRecord> = if project_id.trim().is_empty() {
            self.sessions.clone()
        } else {
            let filtered: Vec<_> = self
                .sessions
                .iter()
                .filter(|s| s.project_id == project_id)
                .cloned()
                .collect();
            if filtered.is_empty() {
                self.sessions.clone()
            } else {
                filtered
            }
        };

        let messages: Vec<ChatMessageRecord> = self
            .messages
            .iter()
            .filter(|m| m.session_id == resolved_session)
            .cloned()
            .collect();

        let active_diff = self
            .active_diff_path
            .as_ref()
            .map(|(path, staged)| self.git_diff(path, *staged));

        let models = self
            .models
            .iter()
            .map(|m| {
                let provider_enabled = self
                    .providers
                    .iter()
                    .find(|p| p.id == m.provider_id)
                    .map(|p| p.enabled)
                    .unwrap_or(m.available);
                RouterModelRecord {
                    available: provider_enabled,
                    ..m.clone()
                }
            })
            .collect();

        ChatSnapshotData {
            active_session_id: resolved_session,
            selected_engine_id: self.selected_engine_id.clone(),
            selected_model_id: self.selected_model_id.clone(),
            permission_mode: self.permission_mode.clone(),
            sessions,
            messages,
            models,
            active_diff,
        }
    }

    pub fn ops_snapshot(&self, company_id: &str, project_id: &str) -> OrgOpsResult {
        let resolved_company = if company_id.trim().is_empty() {
            self.active_company_id.as_str()
        } else {
            company_id.trim()
        };

        let company = self
            .companies
            .iter()
            .find(|c| c.id == resolved_company)
            .or_else(|| self.companies.first());

        let (company_name, company_mission, cid) = match company {
            Some(c) => (c.name.clone(), c.mission.clone(), c.id.as_str()),
            None => ("ND Labs".into(), String::new(), "co-nd"),
        };

        let tasks: Vec<OrgTaskRecord> = self
            .tasks
            .iter()
            .filter(|t| {
                t.company_id == cid
                    && (project_id.trim().is_empty()
                        || project_id.trim() == "__personal__"
                        || t.project_id == project_id.trim())
            })
            .cloned()
            .collect();

        let agents: Vec<OrgAgentRecord> = self
            .agents
            .iter()
            .filter(|a| a.company_id == cid)
            .cloned()
            .collect();

        let active_runs = agents
            .iter()
            .filter(|a| a.status == "working" || a.status == "reviewing")
            .count() as f64;
        let completed_tasks = tasks.iter().filter(|t| t.status == "completed").count() as f64;

        OpsSnapshotData {
            org: OrgSnapshotData {
                company_name,
                company_mission,
                tasks,
                agents,
                active_runs,
                completed_tasks,
            },
            git: self.git.clone(),
            extensions: self.extensions.clone(),
            providers: self.providers.clone(),
            token_saver: self.token_saver.clone(),
            host_bridges: self.host_bridges.clone(),
        }
    }

    pub fn git_diff(&self, relative_path: &str, staged: bool) -> DiffDocumentRecord {
        let clean = normalize_rel_path(relative_path.trim()).unwrap_or_default();
        if clean.is_empty() {
            return DiffDocumentRecord {
                relative_path: String::new(),
                staged,
                additions: 0.0,
                deletions: 0.0,
                lines: Vec::new(),
            };
        }

        if let Some(found) = self
            .git
            .diffs
            .iter()
            .find(|d| d.relative_path == clean && d.staged == staged)
            .or_else(|| self.git.diffs.iter().find(|d| d.relative_path == clean))
        {
            return DiffDocumentRecord {
                staged,
                ..found.clone()
            };
        }

        DiffDocumentRecord {
            relative_path: clean.clone(),
            staged,
            additions: 0.0,
            deletions: 0.0,
            lines: vec![DiffLineRecord {
                kind: "hunk".into(),
                old_line: "@@".into(),
                new_line: "@@".into(),
                text: format!("No diff hunks available for {clean}"),
            }],
        }
    }

    // --- Mutations ---

    pub fn set_workspace_profile(&mut self, profile: &str) -> (Reply, &'static [&'static str]) {
        match profile.trim() {
            "general" | "coding" => {
                self.workspace_profile = profile.trim().into();
                (
                    Reply::ok(format!(
                        "Workspace profile set to {}",
                        self.workspace_profile
                    )),
                    &["shell"],
                )
            }
            other => (
                Reply::err(
                    "invalid_profile",
                    format!("Unsupported workspace profile `{other}`"),
                ),
                &[],
            ),
        }
    }

    pub fn set_coding_surface(&mut self, surface: &str) -> (Reply, &'static [&'static str]) {
        match surface.trim() {
            "workbench" | "nd" => {
                self.coding_surface = "workbench".into();
                (
                    Reply::ok("Coding surface switched to workbench"),
                    &["shell"],
                )
            }
            "dsh" => {
                self.coding_surface = "dsh".into();
                (Reply::ok("Coding surface switched to dsh"), &["shell"])
            }
            other => (
                Reply::err(
                    "invalid_surface",
                    format!("Unsupported coding surface `{other}`"),
                ),
                &[],
            ),
        }
    }

    pub fn set_theme_mode(&mut self, mode: &str) -> (Reply, &'static [&'static str]) {
        match mode.trim() {
            "system" | "light" | "dark" => {
                self.theme_mode = mode.trim().into();
                (
                    Reply::ok(format!("Theme mode set to {}", self.theme_mode)),
                    &["shell"],
                )
            }
            other => (
                Reply::err("invalid_theme", format!("Unsupported theme mode `{other}`")),
                &[],
            ),
        }
    }

    pub fn switch_company(&mut self, company_id: &str) -> (Reply, &'static [&'static str]) {
        let id = company_id.trim();
        let Some(company) = self.companies.iter().find(|c| c.id == id).cloned() else {
            return (
                Reply::err("not_found", format!("Company `{id}` not found")),
                &[],
            );
        };
        self.active_company_id = company.id.clone();
        if !self
            .projects
            .iter()
            .any(|p| p.id == self.active_project_id && p.company_id == company.id)
        {
            if let Some(first_proj) = self.projects.iter().find(|p| p.company_id == company.id) {
                self.active_project_id = first_proj.id.clone();
            }
        }
        (
            Reply::ok(format!("Switched company to {}", company.name)),
            &["shell", "ops", "chat"],
        )
    }

    pub fn create_company(
        &mut self,
        name: &str,
        mission: &str,
    ) -> (Reply, &'static [&'static str]) {
        let clean_name = name.trim();
        if clean_name.is_empty() {
            return (
                Reply::err("invalid_name", "Company name cannot be empty"),
                &[],
            );
        }
        let seq = self.next_seq();
        let company_id = format!("co-{seq}");
        let project_id = format!("proj-{seq}");
        let clean_mission = if mission.trim().is_empty() {
            format!("Deliver governed agent workflows for {clean_name}.")
        } else {
            mission.trim().to_string()
        };

        self.companies.push(CompanyRecord {
            id: company_id.clone(),
            name: clean_name.to_string(),
            mission: clean_mission.clone(),
            status: "active".into(),
            autonomy_level: 1.0,
        });
        self.projects.push(ProjectRecord {
            id: project_id.clone(),
            company_id: company_id.clone(),
            name: format!("{clean_name} Core"),
            objective: clean_mission,
            status: "planning".into(),
            workspace_path: format!("/workspace/{}", slugify(clean_name)),
            progress: 0.0,
            branch: "main".into(),
        });
        self.active_company_id = company_id;
        self.active_project_id = project_id;
        (
            Reply::ok(format!("Created company {clean_name}")),
            &["shell", "ops", "chat"],
        )
    }

    pub fn remove_company(&mut self, company_id: &str) -> (Reply, &'static [&'static str]) {
        let id = company_id.trim();
        if self.companies.len() <= 1 {
            return (
                Reply::err("last_company", "At least one company must remain"),
                &[],
            );
        }
        let Some(pos) = self.companies.iter().position(|c| c.id == id) else {
            return (
                Reply::err("not_found", format!("Company `{id}` not found")),
                &[],
            );
        };
        let removed = self.companies.remove(pos);
        self.projects.retain(|p| p.company_id != id);
        self.tasks.retain(|t| t.company_id != id);
        self.agents.retain(|a| a.company_id != id);

        if self.active_company_id == id {
            if let Some(next_co) = self.companies.first() {
                self.active_company_id = next_co.id.clone();
                self.active_project_id = self
                    .projects
                    .iter()
                    .find(|p| p.company_id == next_co.id)
                    .map(|p| p.id.clone())
                    .unwrap_or_else(|| "personal".into());
            }
        }
        (
            Reply::ok(format!("Removed company {}", removed.name)),
            &["shell", "ops", "chat"],
        )
    }

    pub fn switch_project(&mut self, project_id: &str) -> (Reply, &'static [&'static str]) {
        let id = project_id.trim();
        if id == "__personal__" {
            self.active_project_id = "__personal__".into();
            if let Some(ws) = self
                .saved_workspaces
                .iter()
                .find(|w| w.project_id == "__personal__")
                .cloned()
            {
                self.active_workspace_id = ws.id;
            }
            if let Some(sess) = self
                .sessions
                .iter()
                .find(|s| s.project_id == "__personal__" && !s.archived)
            {
                self.active_session_id = sess.id.clone();
            }
            return (
                Reply::ok("Switched project to Personal"),
                &["shell", "chat", "ops", "workspace"],
            );
        }
        let Some(project) = self.projects.iter().find(|p| p.id == id).cloned() else {
            return (
                Reply::err("not_found", format!("Project `{id}` not found")),
                &[],
            );
        };
        self.active_project_id = project.id.clone();
        if !project.company_id.is_empty() {
            self.active_company_id = project.company_id.clone();
        }
        if let Some(ws) = self
            .saved_workspaces
            .iter()
            .find(|w| w.project_id == project.id)
            .cloned()
        {
            self.active_workspace_id = ws.id;
        }
        if let Some(sess) = self
            .sessions
            .iter()
            .find(|s| s.project_id == project.id && !s.archived)
        {
            self.active_session_id = sess.id.clone();
        }
        (
            Reply::ok(format!("Switched project to {}", project.name)),
            &["shell", "chat", "ops", "workspace"],
        )
    }

    pub fn open_saved_workspace(&mut self, workspace_id: &str) -> (Reply, &'static [&'static str]) {
        let id = workspace_id.trim();
        let Some(ws) = self.saved_workspaces.iter().find(|w| w.id == id).cloned() else {
            return (
                Reply::err("not_found", format!("Workspace `{id}` not found")),
                &[],
            );
        };
        self.active_workspace_id = ws.id.clone();
        if !ws.company_id.is_empty() {
            self.active_company_id = ws.company_id.clone();
        }
        if !ws.project_id.is_empty() {
            self.active_project_id = ws.project_id.clone();
        }
        self.git.repo_root = ws.root.clone();
        self.git.branch = ws.branch.clone();
        (
            Reply::ok(format!("Opened workspace {}", ws.name)),
            &["shell", "workspace", "git", "ops"],
        )
    }

    pub fn create_chat_session(
        &mut self,
        project_id: &str,
        title: &str,
        engine_id: &str,
        model_id: &str,
    ) -> (Reply, &'static [&'static str]) {
        let seq = self.next_seq();
        let resolved_project = if project_id.trim().is_empty() {
            self.active_project_id.clone()
        } else {
            project_id.trim().to_string()
        };
        let resolved_engine = if engine_id.trim().is_empty() {
            self.selected_engine_id.clone()
        } else {
            engine_id.trim().to_string()
        };
        let resolved_model = if model_id.trim().is_empty() {
            self.selected_model_id.clone()
        } else {
            model_id.trim().to_string()
        };
        let resolved_title = if title.trim().is_empty() {
            format!("ND Session #{seq}")
        } else {
            title.trim().to_string()
        };
        let session_id = format!("sess-{seq}");
        let proj_name = self.project_name(&resolved_project);

        self.sessions.insert(
            0,
            ChatSessionRecord {
                id: session_id.clone(),
                title: resolved_title.clone(),
                engine_id: resolved_engine.clone(),
                model: resolved_model.clone(),
                project_id: resolved_project,
                project_name: proj_name,
                running: false,
                archived: false,
                updated_label: "Just now".into(),
                preview: "New conversation ready.".into(),
            },
        );
        self.active_session_id = session_id.clone();
        self.selected_engine_id = resolved_engine;
        self.selected_model_id = resolved_model;
        self.harness.session_id = session_id;
        (
            Reply::ok(format!("Created chat session `{resolved_title}`")),
            &["chat", "shell"],
        )
    }

    pub fn select_chat_session(&mut self, session_id: &str) -> (Reply, &'static [&'static str]) {
        let id = session_id.trim();
        let Some(sess) = self.sessions.iter().find(|s| s.id == id).cloned() else {
            return (
                Reply::err("not_found", format!("Chat session `{id}` not found")),
                &[],
            );
        };
        self.active_session_id = sess.id.clone();
        self.selected_engine_id = sess.engine_id;
        self.selected_model_id = sess.model;
        self.harness.session_id = sess.id;
        (
            Reply::ok(format!("Selected session {}", sess.title)),
            &["chat", "shell"],
        )
    }

    pub fn send_chat_message(
        &mut self,
        session_id: &str,
        prompt: &str,
        engine_id: &str,
        model_id: &str,
        permission_mode: &str,
    ) -> (Reply, &'static [&'static str]) {
        let clean_prompt = prompt.trim();
        if clean_prompt.is_empty() {
            return (Reply::err("empty_prompt", "Prompt cannot be empty"), &[]);
        }
        let target_id = if session_id.trim().is_empty() {
            self.active_session_id.clone()
        } else {
            session_id.trim().to_string()
        };
        let Some(sess_idx) = self.sessions.iter().position(|s| s.id == target_id) else {
            return (
                Reply::err("not_found", format!("Chat session `{target_id}` not found")),
                &[],
            );
        };

        let resolved_engine = if engine_id.trim().is_empty() {
            self.sessions[sess_idx].engine_id.clone()
        } else {
            engine_id.trim().to_string()
        };
        let resolved_model = if model_id.trim().is_empty() {
            self.sessions[sess_idx].model.clone()
        } else {
            model_id.trim().to_string()
        };
        if !permission_mode.trim().is_empty() {
            self.permission_mode = permission_mode.trim().to_string();
        }

        let user_seq = self.next_seq();
        let assistant_seq = self.next_seq();

        self.messages.push(ChatMessageRecord {
            id: format!("msg-{user_seq}"),
            session_id: target_id.clone(),
            role: "user".into(),
            author: "You".into(),
            content: clean_prompt.to_string(),
            tool_name: String::new(),
            tool_status: String::new(),
            timestamp_label: "Just now".into(),
        });

        let ws_name = self.active_workspace().name;
        let reply_text = format!(
            "[{resolved_engine} · {resolved_model} · {}] Processed request in workspace `{ws_name}`: \"{}\". State verified via nd-exact-data.",
            self.permission_mode,
            truncate_chars(clean_prompt, 96),
        );
        self.messages.push(ChatMessageRecord {
            id: format!("msg-{assistant_seq}"),
            session_id: target_id.clone(),
            role: "assistant".into(),
            author: engine_label(&resolved_engine).into(),
            content: reply_text.clone(),
            tool_name: String::new(),
            tool_status: String::new(),
            timestamp_label: "Just now".into(),
        });

        self.sessions[sess_idx].engine_id = resolved_engine.clone();
        self.sessions[sess_idx].model = resolved_model.clone();
        self.sessions[sess_idx].updated_label = "Just now".into();
        self.sessions[sess_idx].preview = truncate_chars(&reply_text, 72);
        self.active_session_id = target_id.clone();
        self.selected_engine_id = resolved_engine;
        self.selected_model_id = resolved_model.clone();
        self.harness.model = resolved_model;
        self.harness.session_id = target_id;

        if self.token_saver.enabled {
            self.token_saver.tokens_saved += 120.0;
            self.token_saver.estimated_saved_usd += 0.01;
        }

        (Reply::ok("Message sent"), &["chat", "shell", "ops"])
    }

    pub fn select_chat_model(
        &mut self,
        session_id: &str,
        model_id: &str,
    ) -> (Reply, &'static [&'static str]) {
        let model = model_id.trim();
        if !self.models.iter().any(|m| m.id == model) {
            return (
                Reply::err("not_found", format!("Model `{model}` is not in catalog")),
                &[],
            );
        }
        let target_id = if session_id.trim().is_empty() {
            self.active_session_id.as_str()
        } else {
            session_id.trim()
        };
        if let Some(sess) = self.sessions.iter_mut().find(|s| s.id == target_id) {
            sess.model = model.to_string();
        }
        self.selected_model_id = model.to_string();
        self.harness.model = model.to_string();
        (
            Reply::ok(format!("Selected model {model}")),
            &["chat", "shell"],
        )
    }

    pub fn archive_chat_session(&mut self, session_id: &str) -> (Reply, &'static [&'static str]) {
        let id = session_id.trim();
        let Some(pos) = self.sessions.iter().position(|s| s.id == id) else {
            return (
                Reply::err("not_found", format!("Chat session `{id}` not found")),
                &[],
            );
        };
        let next_archived = !self.sessions[pos].archived;
        self.sessions[pos].archived = next_archived;
        if next_archived && self.active_session_id == id {
            if let Some(fallback) = self.sessions.iter().find(|s| !s.archived) {
                self.active_session_id = fallback.id.clone();
            }
        }
        let label = if next_archived {
            "Archived"
        } else {
            "Unarchived"
        };
        (
            Reply::ok(format!("{label} session {}", self.sessions[pos].title)),
            &["chat"],
        )
    }

    pub fn create_org_task(
        &mut self,
        project_id: &str,
        title: &str,
        priority: &str,
    ) -> (Reply, &'static [&'static str]) {
        let clean_title = title.trim();
        if clean_title.is_empty() {
            return (
                Reply::err("invalid_title", "Task title cannot be empty"),
                &[],
            );
        }
        let clean_priority = match priority.trim() {
            "" => "medium",
            p @ ("low" | "medium" | "high" | "urgent" | "critical") => p,
            other => {
                return (
                    Reply::err(
                        "invalid_priority",
                        format!("Unsupported priority `{other}`"),
                    ),
                    &[],
                );
            }
        };
        let resolved_project = if project_id.trim().is_empty() {
            self.active_project_id.clone()
        } else {
            project_id.trim().to_string()
        };
        let company_id = self
            .projects
            .iter()
            .find(|p| p.id == resolved_project)
            .map(|p| p.company_id.clone())
            .filter(|c| !c.is_empty())
            .unwrap_or_else(|| self.active_company_id.clone());

        let seq = self.next_seq();
        self.tasks.insert(
            0,
            OrgTaskRecord {
                id: format!("task-{seq}"),
                company_id,
                project_id: resolved_project,
                title: clean_title.to_string(),
                status: "ready".into(),
                priority: clean_priority.to_string(),
                assignee_name: "ND Architect".into(),
                assignee_kind: "agent".into(),
                updated_label: "Just now".into(),
            },
        );
        (
            Reply::ok(format!("Created task `{clean_title}`")),
            &["ops", "shell"],
        )
    }

    pub fn update_org_task_status(
        &mut self,
        task_id: &str,
        status: &str,
    ) -> (Reply, &'static [&'static str]) {
        let clean_status = match status.trim() {
            s @ ("backlog" | "ready" | "in_progress" | "review" | "blocked" | "completed") => s,
            other => {
                return (
                    Reply::err(
                        "invalid_status",
                        format!("Unsupported task status `{other}`"),
                    ),
                    &[],
                );
            }
        };
        let id = task_id.trim();
        let Some(task) = self.tasks.iter_mut().find(|t| t.id == id) else {
            return (
                Reply::err("not_found", format!("Task `{id}` not found")),
                &[],
            );
        };
        task.status = clean_status.to_string();
        task.updated_label = "Just now".into();
        (
            Reply::ok(format!("Updated task `{}` to {clean_status}", task.title)),
            &["ops", "shell"],
        )
    }

    pub fn git_stage_path(
        &mut self,
        relative_path: &str,
        staged: bool,
    ) -> (Reply, &'static [&'static str]) {
        let Some(clean) = normalize_rel_path(relative_path.trim()) else {
            return (Reply::err("invalid_path", "Invalid relative path"), &[]);
        };
        let Some(change) = self.git.changes.iter_mut().find(|c| c.path == clean) else {
            return (
                Reply::err("not_found", format!("Changed path `{clean}` not found")),
                &[],
            );
        };
        change.staged = staged;
        for diff in &mut self.git.diffs {
            if diff.relative_path == clean {
                diff.staged = staged;
            }
        }
        let verb = if staged { "Staged" } else { "Unstaged" };
        (
            Reply::ok(format!("{verb} {clean}")),
            &["ops", "git", "chat"],
        )
    }

    pub fn git_commit_changes(&mut self, message: &str) -> (Reply, &'static [&'static str]) {
        let clean = message.trim();
        if clean.is_empty() {
            return (
                Reply::err("empty_message", "Commit message cannot be empty"),
                &[],
            );
        }
        let staged_paths: Vec<String> = self
            .git
            .changes
            .iter()
            .filter(|c| c.staged)
            .map(|c| c.path.clone())
            .collect();
        if staged_paths.is_empty() {
            return (
                Reply::err(
                    "nothing_staged",
                    "Stage at least one file before committing",
                ),
                &[],
            );
        }
        let seq = self.next_seq();
        let short_hash = format!("nd{:05x}", seq);
        self.git.changes.retain(|c| !c.staged);
        self.git
            .diffs
            .retain(|d| !staged_paths.contains(&d.relative_path));
        self.git.ahead += 1.0;
        self.git.recent_commit = format!("{short_hash} {clean}");
        (
            Reply::ok(format!(
                "Committed {} file(s) as {short_hash}",
                staged_paths.len()
            )),
            &["ops", "git", "chat"],
        )
    }

    pub fn toggle_extension(
        &mut self,
        extension_id: &str,
        enabled: bool,
    ) -> (Reply, &'static [&'static str]) {
        let id = extension_id.trim();
        let Some(ext) = self.extensions.iter_mut().find(|e| e.id == id) else {
            return (
                Reply::err("not_found", format!("Extension `{id}` not found")),
                &[],
            );
        };
        if enabled && !ext.installed {
            return (
                Reply::err(
                    "not_installed",
                    format!("Install `{}` before enabling", ext.name),
                ),
                &[],
            );
        }
        ext.enabled = enabled;
        let state = if enabled { "enabled" } else { "disabled" };
        (Reply::ok(format!("{} {state}", ext.name)), &["ops"])
    }

    pub fn install_extension(&mut self, extension_id: &str) -> (Reply, &'static [&'static str]) {
        let id = extension_id.trim();
        let Some(ext) = self.extensions.iter_mut().find(|e| e.id == id) else {
            return (
                Reply::err("not_found", format!("Extension `{id}` not found")),
                &[],
            );
        };
        ext.installed = true;
        ext.enabled = true;
        (
            Reply::ok(format!("Installed {} via nd-core snapshot", ext.name)),
            &["ops"],
        )
    }

    pub fn toggle_provider_route(
        &mut self,
        provider_id: &str,
        enabled: bool,
    ) -> (Reply, &'static [&'static str]) {
        let id = provider_id.trim();
        let Some(provider) = self.providers.iter_mut().find(|p| p.id == id) else {
            return (
                Reply::err("not_found", format!("Provider `{id}` not found")),
                &[],
            );
        };
        provider.enabled = enabled;
        if !enabled {
            provider.status = "idle".into();
        } else if provider.status == "idle" {
            provider.status = "ok".into();
        }
        let label = if enabled { "enabled" } else { "disabled" };
        (
            Reply::ok(format!("Provider {} {label}", provider.name)),
            &["ops", "chat"],
        )
    }

    pub fn ping_provider_route(&mut self, provider_id: &str) -> (Reply, &'static [&'static str]) {
        let id = provider_id.trim();
        let seq = self.next_seq();
        let Some(provider) = self.providers.iter_mut().find(|p| p.id == id) else {
            return (
                Reply::err("not_found", format!("Provider `{id}` not found")),
                &[],
            );
        };
        if !provider.enabled {
            provider.status = "idle".into();
            provider.latency_ms = 0.0;
            return (
                Reply::err(
                    "disabled",
                    format!("Enable {} before pinging", provider.name),
                ),
                &["ops"],
            );
        }
        provider.status = "ok".into();
        provider.latency_ms = (45 + (seq % 140)) as f64;
        (
            Reply::ok(format!(
                "{} responded in {:.0} ms",
                provider.name, provider.latency_ms
            )),
            &["ops"],
        )
    }

    pub fn save_token_saver(
        &mut self,
        mode: &str,
        budget_usd: f64,
    ) -> (Reply, &'static [&'static str]) {
        let clean_mode = match mode.trim() {
            m @ ("off" | "automatic" | "advanced") => m,
            other => {
                return (
                    Reply::err(
                        "invalid_mode",
                        format!("Unsupported Token Saver mode `{other}`"),
                    ),
                    &[],
                );
            }
        };
        if !budget_usd.is_finite() || budget_usd < 0.0 {
            return (
                Reply::err(
                    "invalid_budget",
                    "Monthly budget must be a finite non-negative number",
                ),
                &[],
            );
        }
        self.token_saver.mode = clean_mode.to_string();
        self.token_saver.enabled = clean_mode != "off";
        self.token_saver.monthly_budget_usd = budget_usd;
        (
            Reply::ok(format!(
                "Token Saver set to {clean_mode} (${budget_usd:.2}/mo)"
            )),
            &["ops"],
        )
    }
}

pub type OrgOpsResult = OpsSnapshotData;

fn normalize_rel_dir(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "." || trimmed == "./" {
        return Some(String::new());
    }
    normalize_rel_path(trimmed)
}

pub fn normalize_rel_path(raw: &str) -> Option<String> {
    let replaced = raw.replace('\\', "/");
    let trimmed = replaced.trim();
    if trimmed.is_empty() || trimmed.starts_with('/') || trimmed.contains(':') {
        return None;
    }
    let mut parts = Vec::new();
    for seg in trimmed.split('/') {
        match seg {
            "" | "." => continue,
            ".." => return None,
            other => parts.push(other),
        }
    }
    if parts.is_empty() {
        return None;
    }
    Some(parts.join("/"))
}

fn slugify(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "workspace".into()
    } else {
        out
    }
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    let mut out: String = text.chars().take(max_chars).collect();
    if text.chars().count() > max_chars {
        out.push('…');
    }
    out
}

fn engine_label(engine_id: &str) -> &'static str {
    match engine_id {
        "nd-native" => "ND Native",
        "nd-harness" => "DeepSeek Harness",
        "codex-cli" => "Codex CLI",
        "chatgpt-web" => "ChatGPT Web",
        "gemini-web" => "Gemini Web",
        _ => "ND Agent",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_listing_and_confinement() {
        let state = NdDshState::default();
        let root_entries = state.workspace_entries("");
        assert!(root_entries
            .iter()
            .any(|e| e.name == "crates" && e.kind == "directory"));
        assert!(root_entries
            .iter()
            .any(|e| e.name == "AGENTS.md" && e.kind == "file"));

        let crates_entries = state.workspace_entries("crates");
        assert!(crates_entries.iter().any(|e| e.name == "nd-runtime"));

        assert!(state.workspace_entries("../outside").is_empty());
        let blocked = state.read_workspace_file("../Cargo.toml");
        assert!(blocked.content.contains("Path rejected"));

        let agents = state.read_workspace_file("AGENTS.md");
        assert!(agents.content.contains("ND owns the product control plane"));
        assert_eq!(agents.language, "markdown");
    }

    #[test]
    fn company_lifecycle_and_validation() {
        let mut state = NdDshState::default();
        let (bad, _) = state.create_company("  ", "ignored");
        assert!(!bad.ok);

        let (ok, topics) = state.create_company("Acme AI", "Ship fast");
        assert!(ok.ok);
        assert!(topics.contains(&"shell"));
        assert_eq!(state.companies.len(), 3);
        assert!(state.active_company_id.starts_with("co-"));

        let created_id = state.active_company_id.clone();
        let (removed, _) = state.remove_company(&created_id);
        assert!(removed.ok);
        assert_eq!(state.companies.len(), 2);
    }

    #[test]
    fn chat_and_git_workflows() {
        let mut state = NdDshState::default();
        let (created, _) = state.create_chat_session(
            "proj-nd-dsh",
            "Verify Seam",
            "nd-native",
            "deepseek-reasoner",
        );
        assert!(created.ok);
        let sid = state.active_session_id.clone();

        let (sent, _) =
            state.send_chat_message(&sid, "Summarize protocol bounds", "", "", "read-only");
        assert!(sent.ok);
        let snap = state.chat_snapshot("proj-nd-dsh", &sid);
        assert_eq!(snap.messages.len(), 2);
        assert_eq!(snap.permission_mode, "read-only");

        let (stage_res, _) = state.git_stage_path("crates/nd-router/src/catalog.rs", true);
        assert!(stage_res.ok);
        let (commit_res, _) = state.git_commit_changes("chore: update catalog");
        assert!(commit_res.ok);
        assert!(state.git.recent_commit.contains("chore: update catalog"));
    }

    #[test]
    fn extensions_providers_and_token_saver() {
        let mut state = NdDshState::default();
        let (fail_toggle, _) = state.toggle_extension("nd.openspec-hub", true);
        assert!(!fail_toggle.ok);

        let (install, _) = state.install_extension("nd.openspec-hub");
        assert!(install.ok);
        assert!(
            state
                .extensions
                .iter()
                .find(|e| e.id == "nd.openspec-hub")
                .unwrap()
                .enabled
        );

        let (ping, _) = state.ping_provider_route("prov-deepseek");
        assert!(ping.ok);

        let (ts_bad, _) = state.save_token_saver("invalid", 10.0);
        assert!(!ts_bad.ok);
        let (ts_ok, _) = state.save_token_saver("advanced", 40.0);
        assert!(ts_ok.ok);
        assert_eq!(state.token_saver.mode, "advanced");
    }
}
