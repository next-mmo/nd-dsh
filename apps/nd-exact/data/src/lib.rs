//! ND-DSH Exact DataSource (`nd_exact_data::NDDSHApp`).
//!
//! Answers all Contract queries and mutations declared across `app.contract`,
//! `chat.contract`, and `ops.contract` using typed structs generated from
//! `shapes.contract` (`OUT_DIR/shapes.rs`).

#![forbid(unsafe_code)]

pub mod model;
pub mod seed;
pub mod state;

use exact_runner::{Answer, Changed, DataError, DataSource, Store, Value};
use model::{
    DiffDocumentRecord, ExtensionRecord, HostBridgeRecord, ProjectRecord, ProviderRouteRecord,
    Reply, WorkspaceEntryRecord, WorkspaceRecord,
};
use state::NdDshState;

#[allow(dead_code, clippy::all)]
mod shapes {
    include!(concat!(env!("OUT_DIR"), "/shapes.rs"));
}

use shapes::{
    ContractValue, NdChatMessage, NdChatSession, NdChatSnapshot, NdCompany, NdDiffDocument,
    NdDiffHunkLine, NdExtensionItem, NdGitChange, NdGitStatus, NdHarnessStatus, NdHostBridgeItem,
    NdOpsSnapshot, NdOrgAgent, NdOrgSnapshot, NdOrgTask, NdProject, NdProviderRoute, NdReply,
    NdRouterModel, NdShellSnapshot, NdTokenSaverConfig, NdWorkspace, NdWorkspaceEntry,
    NdWorkspaceFile,
};

/// The ND-DSH Exact application data source.
#[derive(Default)]
pub struct NDDSHApp {
    state: NdDshState,
    changed: Option<Changed>,
}

impl DataSource for NDDSHApp {
    fn app_id(&self) -> &str {
        "ai.nd.dsh"
    }

    fn changes(&mut self, changed: Changed) {
        self.changed = Some(changed);
    }

    fn query(&mut self, source: &str, args: &[Value]) -> Result<Value, DataError> {
        self.dispatch(None, source, args)
    }

    fn answer(
        &mut self,
        store: &mut Store,
        source: &str,
        args: &[Value],
    ) -> Result<Answer, DataError> {
        self.dispatch(Some(store), source, args).map(Answer::Now)
    }
}

impl NDDSHApp {
    fn dispatch(
        &mut self,
        store: Option<&mut Store>,
        source: &str,
        args: &[Value],
    ) -> Result<Value, DataError> {
        match source {
            // --- Queries ---
            "shellSnapshot" => {
                expect_arity(source, args, 0)?;
                observe(store, &["shell"]);
                Ok(to_shell_snapshot(self.state.shell_snapshot()).to_value())
            }
            "workspaceEntries" => {
                let dir = arg_str(source, args, 0)?;
                observe(store, &["workspace"]);
                let list: Vec<NdWorkspaceEntry> = self
                    .state
                    .workspace_entries(dir)
                    .into_iter()
                    .map(to_workspace_entry)
                    .collect();
                Ok(list.to_value())
            }
            "workspaceSearch" => {
                let query = arg_str(source, args, 0)?;
                observe(store, &["workspace"]);
                let list: Vec<NdWorkspaceEntry> = self
                    .state
                    .workspace_search(query)
                    .into_iter()
                    .map(to_workspace_entry)
                    .collect();
                Ok(list.to_value())
            }
            "readWorkspaceFile" => {
                let path = arg_str(source, args, 0)?;
                observe(store, &["workspace"]);
                let f = self.state.read_workspace_file(path);
                Ok(NdWorkspaceFile {
                    relative_path: f.relative_path,
                    name: f.name,
                    language: f.language,
                    content: f.content,
                    truncated: f.truncated,
                    line_count: f.line_count,
                }
                .to_value())
            }
            "chatSnapshot" => {
                let project_id = arg_str(source, args, 0)?;
                let session_id = arg_str(source, args, 1)?;
                observe(store, &["chat"]);
                Ok(to_chat_snapshot(self.state.chat_snapshot(project_id, session_id)).to_value())
            }
            "opsSnapshot" => {
                let company_id = arg_str(source, args, 0)?;
                let project_id = arg_str(source, args, 1)?;
                observe(store, &["ops", "git"]);
                Ok(to_ops_snapshot(self.state.ops_snapshot(company_id, project_id)).to_value())
            }
            "gitDiff" => {
                let path = arg_str(source, args, 0)?;
                let staged = arg_bool(source, args, 1)?;
                observe(store, &["git"]);
                Ok(to_diff_document(self.state.git_diff(path, staged)).to_value())
            }

            // --- Shell Mutations ---
            "setWorkspaceProfile" => {
                let profile = arg_str(source, args, 0)?;
                let (reply, topics) = self.state.set_workspace_profile(profile);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }
            "setCodingSurface" => {
                let surface = arg_str(source, args, 0)?;
                let (reply, topics) = self.state.set_coding_surface(surface);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }
            "setThemeMode" => {
                let mode = arg_str(source, args, 0)?;
                let (reply, topics) = self.state.set_theme_mode(mode);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }
            "switchCompany" => {
                let company_id = arg_str(source, args, 0)?;
                let (reply, topics) = self.state.switch_company(company_id);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }
            "createCompany" => {
                let name = arg_str(source, args, 0)?;
                let mission = arg_str(source, args, 1)?;
                let (reply, topics) = self.state.create_company(name, mission);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }
            "removeCompany" => {
                let company_id = arg_str(source, args, 0)?;
                let (reply, topics) = self.state.remove_company(company_id);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }
            "switchProject" => {
                let project_id = arg_str(source, args, 0)?;
                let (reply, topics) = self.state.switch_project(project_id);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }
            "openSavedWorkspace" => {
                let workspace_id = arg_str(source, args, 0)?;
                let (reply, topics) = self.state.open_saved_workspace(workspace_id);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }

            // --- Chat Mutations ---
            "createChatSession" => {
                let project_id = arg_str(source, args, 0)?;
                let title = arg_str(source, args, 1)?;
                let engine_id = arg_str(source, args, 2)?;
                let model_id = arg_str(source, args, 3)?;
                let (reply, topics) = self
                    .state
                    .create_chat_session(project_id, title, engine_id, model_id);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }
            "selectChatSession" => {
                let session_id = arg_str(source, args, 0)?;
                let (reply, topics) = self.state.select_chat_session(session_id);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }
            "sendChatMessage" => {
                let session_id = arg_str(source, args, 0)?;
                let prompt = arg_str(source, args, 1)?;
                let engine_id = arg_str(source, args, 2)?;
                let model_id = arg_str(source, args, 3)?;
                let permission_mode = arg_str(source, args, 4)?;
                let (reply, topics) = self.state.send_chat_message(
                    session_id,
                    prompt,
                    engine_id,
                    model_id,
                    permission_mode,
                );
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }
            "selectChatModel" => {
                let session_id = arg_str(source, args, 0)?;
                let model_id = arg_str(source, args, 1)?;
                let (reply, topics) = self.state.select_chat_model(session_id, model_id);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }
            "archiveChatSession" => {
                let session_id = arg_str(source, args, 0)?;
                let (reply, topics) = self.state.archive_chat_session(session_id);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }

            // --- Ops Mutations ---
            "createOrgTask" => {
                let project_id = arg_str(source, args, 0)?;
                let title = arg_str(source, args, 1)?;
                let priority = arg_str(source, args, 2)?;
                let (reply, topics) = self.state.create_org_task(project_id, title, priority);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }
            "updateOrgTaskStatus" => {
                let task_id = arg_str(source, args, 0)?;
                let status = arg_str(source, args, 1)?;
                let (reply, topics) = self.state.update_org_task_status(task_id, status);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }
            "gitStagePath" => {
                let relative_path = arg_str(source, args, 0)?;
                let staged = arg_bool(source, args, 1)?;
                let (reply, topics) = self.state.git_stage_path(relative_path, staged);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }
            "gitCommitChanges" => {
                let message = arg_str(source, args, 0)?;
                let (reply, topics) = self.state.git_commit_changes(message);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }
            "toggleExtension" => {
                let extension_id = arg_str(source, args, 0)?;
                let enabled = arg_bool(source, args, 1)?;
                let (reply, topics) = self.state.toggle_extension(extension_id, enabled);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }
            "installExtension" => {
                let extension_id = arg_str(source, args, 0)?;
                let (reply, topics) = self.state.install_extension(extension_id);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }
            "toggleProviderRoute" => {
                let provider_id = arg_str(source, args, 0)?;
                let enabled = arg_bool(source, args, 1)?;
                let (reply, topics) = self.state.toggle_provider_route(provider_id, enabled);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }
            "pingProviderRoute" => {
                let provider_id = arg_str(source, args, 0)?;
                let (reply, topics) = self.state.ping_provider_route(provider_id);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }
            "saveTokenSaver" => {
                let mode = arg_str(source, args, 0)?;
                let budget = arg_num(source, args, 1)?;
                let (reply, topics) = self.state.save_token_saver(mode, budget);
                self.notify(topics);
                Ok(to_reply(reply).to_value())
            }

            _ => Err(DataError::UnknownSource(source.into())),
        }
    }

    fn notify(&self, topics: &[&str]) {
        if let Some(changed) = &self.changed {
            for topic in topics {
                changed.topic(topic);
            }
        }
    }
}

fn observe(store: Option<&mut Store>, topics: &[&str]) {
    if let Some(store) = store {
        for topic in topics {
            store.observe_topic(topic);
        }
    }
}

fn expect_arity(source: &str, args: &[Value], expected: usize) -> Result<(), DataError> {
    if args.len() != expected {
        return Err(DataError::BadArguments(source.into()));
    }
    Ok(())
}

fn arg_str<'a>(source: &str, args: &'a [Value], idx: usize) -> Result<&'a str, DataError> {
    args.get(idx)
        .and_then(Value::as_str)
        .ok_or_else(|| DataError::BadArguments(source.into()))
}

fn arg_bool(source: &str, args: &[Value], idx: usize) -> Result<bool, DataError> {
    args.get(idx)
        .and_then(Value::as_bool)
        .ok_or_else(|| DataError::BadArguments(source.into()))
}

fn arg_num(source: &str, args: &[Value], idx: usize) -> Result<f64, DataError> {
    args.get(idx)
        .and_then(Value::as_number)
        .filter(|n| n.is_finite())
        .ok_or_else(|| DataError::BadArguments(source.into()))
}

fn to_reply(r: Reply) -> NdReply {
    NdReply {
        ok: r.ok,
        error: r.error,
        detail: r.detail,
    }
}

fn to_workspace(w: WorkspaceRecord) -> NdWorkspace {
    NdWorkspace {
        id: w.id,
        root: w.root,
        name: w.name,
        selected_by_user: w.selected_by_user,
        binding: w.binding,
        company_id: w.company_id,
        company_name: w.company_name,
        project_id: w.project_id,
        project_name: w.project_name,
        branch: w.branch,
    }
}

fn to_project(p: ProjectRecord) -> NdProject {
    NdProject {
        id: p.id,
        company_id: p.company_id,
        name: p.name,
        objective: p.objective,
        status: p.status,
        workspace_path: p.workspace_path,
        progress: p.progress,
        branch: p.branch,
    }
}

fn to_workspace_entry(e: WorkspaceEntryRecord) -> NdWorkspaceEntry {
    NdWorkspaceEntry {
        name: e.name,
        relative_path: e.relative_path,
        kind: e.kind,
        extension: e.extension,
        size_label: e.size_label,
    }
}

fn to_shell_snapshot(s: state::ShellSnapshotData) -> NdShellSnapshot {
    NdShellSnapshot {
        workspace_profile: s.workspace_profile,
        coding_surface: s.coding_surface,
        theme_mode: s.theme_mode,
        active_company_id: s.active_company_id,
        active_project_id: s.active_project_id,
        needs_you_count: s.needs_you_count,
        workspace: to_workspace(s.workspace),
        saved_workspaces: s.saved_workspaces.into_iter().map(to_workspace).collect(),
        companies: s
            .companies
            .into_iter()
            .map(|c| NdCompany {
                id: c.id,
                name: c.name,
                mission: c.mission,
                status: c.status,
                autonomy_level: c.autonomy_level,
                project_count: c.project_count,
                task_count: c.task_count,
                agent_count: c.agent_count,
            })
            .collect(),
        projects: s.projects.into_iter().map(to_project).collect(),
        harness: NdHarnessStatus {
            state: s.harness.state,
            provider: s.harness.provider,
            model: s.harness.model,
            runtime_version: s.harness.runtime_version,
            api_key_present: s.harness.api_key_present,
            session_id: s.harness.session_id,
        },
    }
}

fn to_diff_document(d: DiffDocumentRecord) -> NdDiffDocument {
    NdDiffDocument {
        relative_path: d.relative_path,
        staged: d.staged,
        additions: d.additions,
        deletions: d.deletions,
        lines: d
            .lines
            .into_iter()
            .map(|l| NdDiffHunkLine {
                kind: l.kind,
                old_line: l.old_line,
                new_line: l.new_line,
                text: l.text,
            })
            .collect(),
    }
}

fn to_chat_snapshot(c: state::ChatSnapshotData) -> NdChatSnapshot {
    NdChatSnapshot {
        active_session_id: c.active_session_id,
        selected_engine_id: c.selected_engine_id,
        selected_model_id: c.selected_model_id,
        permission_mode: c.permission_mode,
        sessions: c
            .sessions
            .into_iter()
            .map(|s| NdChatSession {
                id: s.id,
                title: s.title,
                engine_id: s.engine_id,
                model: s.model,
                project_id: s.project_id,
                project_name: s.project_name,
                running: s.running,
                archived: s.archived,
                updated_label: s.updated_label,
                preview: s.preview,
            })
            .collect(),
        messages: c
            .messages
            .into_iter()
            .map(|m| NdChatMessage {
                id: m.id,
                session_id: m.session_id,
                role: m.role,
                author: m.author,
                content: m.content,
                tool_name: m.tool_name,
                tool_status: m.tool_status,
                timestamp_label: m.timestamp_label,
            })
            .collect(),
        models: c
            .models
            .into_iter()
            .map(|m| NdRouterModel {
                id: m.id,
                label: m.label,
                provider_id: m.provider_id,
                provider_name: m.provider_name,
                tier: m.tier,
                available: m.available,
            })
            .collect(),
        active_diff: c.active_diff.map(to_diff_document),
    }
}

fn to_extension(e: ExtensionRecord) -> NdExtensionItem {
    NdExtensionItem {
        id: e.id,
        name: e.name,
        description: e.description,
        version: e.version,
        kind: e.kind,
        installed: e.installed,
        enabled: e.enabled,
        has_web_view: e.has_web_view,
    }
}

fn to_provider(p: ProviderRouteRecord) -> NdProviderRoute {
    NdProviderRoute {
        id: p.id,
        name: p.name,
        kind: p.kind,
        base_url: p.base_url,
        enabled: p.enabled,
        has_api_key: p.has_api_key,
        status: p.status,
        latency_ms: p.latency_ms,
    }
}

fn to_host_bridge(b: HostBridgeRecord) -> NdHostBridgeItem {
    NdHostBridgeItem {
        id: b.id,
        title: b.title,
        surface_kind: b.surface_kind,
        status: b.status,
        detail: b.detail,
        active_url: b.active_url,
    }
}

fn to_ops_snapshot(o: state::OpsSnapshotData) -> NdOpsSnapshot {
    NdOpsSnapshot {
        org: NdOrgSnapshot {
            company_name: o.org.company_name,
            company_mission: o.org.company_mission,
            tasks: o
                .org
                .tasks
                .into_iter()
                .map(|t| NdOrgTask {
                    id: t.id,
                    project_id: t.project_id,
                    title: t.title,
                    status: t.status,
                    priority: t.priority,
                    assignee_name: t.assignee_name,
                    assignee_kind: t.assignee_kind,
                    updated_label: t.updated_label,
                })
                .collect(),
            agents: o
                .org
                .agents
                .into_iter()
                .map(|a| NdOrgAgent {
                    id: a.id,
                    name: a.name,
                    role_title: a.role_title,
                    engine_id: a.engine_id,
                    status: a.status,
                    current_task: a.current_task,
                })
                .collect(),
            active_runs: o.org.active_runs,
            completed_tasks: o.org.completed_tasks,
        },
        git: NdGitStatus {
            repo_root: o.git.repo_root,
            branch: o.git.branch,
            ahead: o.git.ahead,
            behind: o.git.behind,
            changes: o
                .git
                .changes
                .into_iter()
                .map(|c| NdGitChange {
                    path: c.path,
                    status: c.status,
                    staged: c.staged,
                })
                .collect(),
            recent_commit: o.git.recent_commit,
        },
        extensions: o.extensions.into_iter().map(to_extension).collect(),
        providers: o.providers.into_iter().map(to_provider).collect(),
        token_saver: NdTokenSaverConfig {
            enabled: o.token_saver.enabled,
            mode: o.token_saver.mode,
            monthly_budget_usd: o.token_saver.monthly_budget_usd,
            estimated_saved_usd: o.token_saver.estimated_saved_usd,
            tokens_saved: o.token_saver.tokens_saved,
            cache_hit_rate_pct: o.token_saver.cache_hit_rate_pct,
        },
        host_bridges: o.host_bridges.into_iter().map(to_host_bridge).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_all_queries_and_mutations() {
        let mut app = NDDSHApp::default();

        // 1. Queries
        let shell_val = app.query("shellSnapshot", &[]).unwrap();
        let shell = NdShellSnapshot::from_value(&shell_val).unwrap();
        assert_eq!(shell.coding_surface, "workbench");
        assert_eq!(shell.workspace_profile, "coding");

        let entries_val = app.query("workspaceEntries", &[Value::str("")]).unwrap();
        let entries = Vec::<NdWorkspaceEntry>::from_value(&entries_val).unwrap();
        assert!(!entries.is_empty());

        let search_val = app.query("workspaceSearch", &[Value::str("App")]).unwrap();
        let searched = Vec::<NdWorkspaceEntry>::from_value(&search_val).unwrap();
        assert!(searched.iter().any(|e| e.relative_path.contains("App")));

        let file_val = app
            .query("readWorkspaceFile", &[Value::str("AGENTS.md")])
            .unwrap();
        let file = NdWorkspaceFile::from_value(&file_val).unwrap();
        assert!(file.line_count >= 1.0);

        let chat_val = app
            .query("chatSnapshot", &[Value::str("proj-nd-dsh"), Value::str("")])
            .unwrap();
        let chat = NdChatSnapshot::from_value(&chat_val).unwrap();
        assert!(!chat.sessions.is_empty());

        let ops_val = app
            .query(
                "opsSnapshot",
                &[Value::str("co-nd"), Value::str("proj-nd-dsh")],
            )
            .unwrap();
        let ops = NdOpsSnapshot::from_value(&ops_val).unwrap();
        assert!(!ops.extensions.is_empty());
        assert!(!ops.host_bridges.is_empty());

        let diff_val = app
            .query(
                "gitDiff",
                &[
                    Value::str("crates/nd-router/src/catalog.rs"),
                    Value::Bool(false),
                ],
            )
            .unwrap();
        let diff = NdDiffDocument::from_value(&diff_val).unwrap();
        assert!(!diff.lines.is_empty());

        // 2. Mutations roundtrip as NdReply
        for (source, args) in [
            ("setWorkspaceProfile", vec![Value::str("general")]),
            ("setCodingSurface", vec![Value::str("dsh")]),
            ("setThemeMode", vec![Value::str("dark")]),
            ("switchCompany", vec![Value::str("co-studio")]),
            (
                "createCompany",
                vec![Value::str("Beta Org"), Value::str("Test mission")],
            ),
            ("switchProject", vec![Value::str("__personal__")]),
            ("openSavedWorkspace", vec![Value::str("ws-nd-dsh")]),
            (
                "createChatSession",
                vec![
                    Value::str("proj-nd-dsh"),
                    Value::str("Test"),
                    Value::str("nd-harness"),
                    Value::str("deepseek-reasoner"),
                ],
            ),
            ("selectChatSession", vec![Value::str("sess-nd-arch")]),
            (
                "sendChatMessage",
                vec![
                    Value::str("sess-nd-arch"),
                    Value::str("Hello Exact"),
                    Value::str("nd-harness"),
                    Value::str("deepseek-reasoner"),
                    Value::str("workspace-write"),
                ],
            ),
            (
                "selectChatModel",
                vec![Value::str("sess-nd-arch"), Value::str("gemini-2.5-pro")],
            ),
            ("archiveChatSession", vec![Value::str("sess-router-lanes")]),
            (
                "createOrgTask",
                vec![
                    Value::str("proj-nd-dsh"),
                    Value::str("Verify Exact"),
                    Value::str("urgent"),
                ],
            ),
            (
                "updateOrgTaskStatus",
                vec![Value::str("task-101"), Value::str("completed")],
            ),
            (
                "gitStagePath",
                vec![
                    Value::str("crates/nd-router/src/catalog.rs"),
                    Value::Bool(true),
                ],
            ),
            ("gitCommitChanges", vec![Value::str("feat: exact tests")]),
            (
                "toggleExtension",
                vec![Value::str("nd.wallpaper-manager"), Value::Bool(true)],
            ),
            ("installExtension", vec![Value::str("nd.openspec-hub")]),
            (
                "toggleProviderRoute",
                vec![Value::str("prov-ovh"), Value::Bool(true)],
            ),
            ("pingProviderRoute", vec![Value::str("prov-deepseek")]),
            (
                "saveTokenSaver",
                vec![Value::str("advanced"), Value::Number(35.0)],
            ),
        ] {
            let reply_val = app.query(source, &args).unwrap();
            let reply = NdReply::from_value(&reply_val).unwrap();
            assert!(
                reply.ok,
                "{source} failed: {} ({})",
                reply.error, reply.detail
            );
        }

        // Unknown source returns UnknownSource
        assert!(matches!(
            app.query("doesNotExist", &[]),
            Err(DataError::UnknownSource(_))
        ));
    }
}
