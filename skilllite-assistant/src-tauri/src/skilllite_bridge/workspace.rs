//! 最近文件、计划、在文件管理器中打开目录、按相对路径读取聊天目录下文件。

use base64::Engine;
use serde::Serialize;

use super::paths::{
    find_project_root, skilllite_chat_root, validate_chat_subdir_relative,
    validate_transcript_log_filename,
};

/// Agent `write_output` / 截图等使用的目录：当前 UI 工作区工程根下的 `output/`。
fn workspace_output_dir(workspace: Option<&str>) -> std::path::PathBuf {
    let raw = workspace
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(".");
    find_project_root(raw).join("output")
}

/// Task step from plan JSON.
#[derive(Debug, Clone, Serialize)]
pub struct PlanStep {
    pub id: u32,
    pub description: String,
    pub completed: bool,
}

/// Plan from ~/.skilllite/chat/plans/.
#[derive(Debug, Clone, Serialize)]
pub struct RecentPlan {
    pub task: String,
    pub steps: Vec<PlanStep>,
}

/// Recent data: memory files, output files, latest plan.
#[derive(Debug, Clone, Serialize)]
pub struct RecentData {
    pub memory_files: Vec<String>,
    pub output_files: Vec<String>,
    pub log_files: Vec<String>,
    pub plan: Option<RecentPlan>,
}

/// Open a directory in the system file manager.
///
/// `workspace` 用于解析工程根下的 `output/`（与 agent 默认 `SKILLLITE_OUTPUT_DIR` 一致）；其它模块仍使用全局 chat 根。
pub fn open_directory(module: &str, workspace: Option<String>) -> Result<(), String> {
    let chat_root = skilllite_chat_root();
    let path = match module {
        "output" => workspace_output_dir(workspace.as_deref()),
        "memory" => chat_root.join("memory"),
        "plan" => chat_root.join("plans"),
        "log" => chat_root.join("transcripts"),
        // chat/prompts（规则与示例等），便于无对比时在外部编辑器修改
        "prompts" => chat_root.join("prompts"),
        "evolution" => chat_root,
        _ => return Err(format!("Unknown module: {}", module)),
    };
    if !path.exists() {
        std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(path.to_string_lossy().to_string())
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        std::process::Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn reveal_in_file_manager(path_str: &str) -> Result<(), String> {
    let raw = std::path::PathBuf::from(path_str.trim());
    if !raw.is_absolute() {
        return Err("需要绝对路径".to_string());
    }
    let path = raw.clone();
    if !path.exists() {
        let rt = crate::skilllite_bridge::local::paths::default_runtime_cache_dir()
            .ok_or_else(|| "无法解析 SkillLite 运行时目录".to_string())?;
        if raw == rt {
            std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
        } else {
            return Err("路径不存在".to_string());
        }
    }
    let path = path.canonicalize().map_err(|e| e.to_string())?;
    reveal_path_in_os(&path)
}

fn reveal_path_in_os(path: &std::path::Path) -> Result<(), String> {
    if path.is_dir() {
        #[cfg(target_os = "macos")]
        {
            std::process::Command::new("open")
                .arg(path)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        #[cfg(target_os = "windows")]
        {
            std::process::Command::new("explorer")
                .arg(path)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            std::process::Command::new("xdg-open")
                .arg(path)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        return Ok(());
    }
    if path.is_file() {
        #[cfg(target_os = "macos")]
        {
            std::process::Command::new("open")
                .arg("-R")
                .arg(path)
                .spawn()
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        #[cfg(target_os = "windows")]
        {
            use std::ffi::OsString;
            let mut arg = OsString::from("/select,");
            arg.push(path.as_os_str());
            std::process::Command::new("explorer")
                .arg(arg)
                .spawn()
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            let parent = path
                .parent()
                .ok_or_else(|| "无法解析文件所在目录".to_string())?;
            std::process::Command::new("xdg-open")
                .arg(parent)
                .spawn()
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
    }
    Err("不是有效的文件或目录".to_string())
}

type FileWithMtime = (String, std::time::SystemTime);

const SYMLINK_REJECTED: &str = "路径包含符号链接，已拒绝";

/// `std::fs` reads and writes follow symlinks. A lexical prefix check still
/// treats `workspace/leak` as inside the workspace when `leak` points outside.
/// Refuse a symlink at `anchor` or at any existing component under it.
/// A missing component is allowed so a new file can be created.
fn reject_symlink_components(
    anchor: &std::path::Path,
    candidate: &std::path::Path,
) -> Result<(), String> {
    match std::fs::symlink_metadata(anchor) {
        Ok(meta) if meta.file_type().is_symlink() => {
            return Err(SYMLINK_REJECTED.to_string());
        }
        Ok(_) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(err.to_string()),
    }
    let rest = candidate
        .strip_prefix(anchor)
        .map_err(|_| "路径超出工作区范围".to_string())?;
    let mut cursor = anchor.to_path_buf();
    for component in rest.components() {
        let std::path::Component::Normal(name) = component else {
            return Err("路径超出工作区范围".to_string());
        };
        cursor.push(name);
        match std::fs::symlink_metadata(&cursor) {
            Ok(meta) if meta.file_type().is_symlink() => {
                return Err(SYMLINK_REJECTED.to_string());
            }
            Ok(_) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => break,
            Err(err) => return Err(err.to_string()),
        }
    }
    Ok(())
}

fn path_is_symlink(path: &std::path::Path) -> bool {
    std::fs::symlink_metadata(path)
        .map(|meta| meta.file_type().is_symlink())
        .unwrap_or(false)
}

fn entry_is_symlink(entry: &std::fs::DirEntry) -> bool {
    match entry.file_type() {
        Ok(kind) => kind.is_symlink(),
        Err(_) => true,
    }
}

fn collect_md_files(dir: &std::path::Path, base: &std::path::Path, out: &mut Vec<FileWithMtime>) {
    if path_is_symlink(dir) || !dir.is_dir() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        if entry_is_symlink(&e) {
            continue;
        }
        let p = e.path();
        if p.is_dir() {
            collect_md_files(&p, base, out);
        } else if p.extension().is_some_and(|e| e == "md") {
            if let Ok(rel) = p.strip_prefix(base) {
                let mtime = p
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::UNIX_EPOCH);
                out.push((rel.to_string_lossy().to_string(), mtime));
            }
        }
    }
}

fn collect_output_files_inner(
    dir: &std::path::Path,
    base: &std::path::Path,
    out: &mut Vec<FileWithMtime>,
) {
    if path_is_symlink(dir) || !dir.is_dir() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    const EXTS: &[&str] = &[
        "md", "html", "htm", "txt", "json", "csv", "png", "jpg", "jpeg", "gif", "webp", "svg",
    ];
    for e in entries.flatten() {
        if entry_is_symlink(&e) {
            continue;
        }
        let p = e.path();
        if p.is_dir() {
            collect_output_files_inner(&p, base, out);
        } else if let Some(ext) = p.extension() {
            let ext_lower = ext.to_string_lossy().to_lowercase();
            if EXTS.contains(&ext_lower.as_str()) {
                if let Ok(rel) = p.strip_prefix(base) {
                    let mtime = p
                        .metadata()
                        .and_then(|m| m.modified())
                        .unwrap_or(std::time::UNIX_EPOCH);
                    out.push((rel.to_string_lossy().to_string(), mtime));
                }
            }
        }
    }
}

fn sort_newest_first(mut items: Vec<FileWithMtime>) -> Vec<String> {
    items.sort_by(|a, b| b.1.cmp(&a.1));
    items.into_iter().map(|(path, _)| path).collect()
}

fn load_memory_files(chat_root: &std::path::Path) -> Vec<String> {
    let memory_dir = chat_root.join("memory");
    let mut out = Vec::new();
    if memory_dir.exists() {
        collect_md_files(&memory_dir, &memory_dir, &mut out);
    }
    sort_newest_first(out)
}

fn load_log_files(chat_root: &std::path::Path) -> Vec<String> {
    let transcripts_dir = chat_root.join("transcripts");
    if path_is_symlink(&transcripts_dir) || !transcripts_dir.is_dir() {
        return vec![];
    }
    let Ok(entries) = std::fs::read_dir(&transcripts_dir) else {
        return vec![];
    };
    let cutoff = std::time::SystemTime::now() - std::time::Duration::from_secs(3 * 24 * 60 * 60);
    let mut out: Vec<FileWithMtime> = Vec::new();
    for e in entries.flatten() {
        if entry_is_symlink(&e) {
            continue;
        }
        let p = e.path();
        if p.extension().is_none_or(|e| e != "jsonl") {
            continue;
        }
        let mtime = p
            .metadata()
            .and_then(|m| m.modified())
            .unwrap_or(std::time::UNIX_EPOCH);
        if mtime < cutoff {
            continue;
        }
        if let Some(name) = p.file_name() {
            out.push((name.to_string_lossy().to_string(), mtime));
        }
    }
    sort_newest_first(out)
}

pub fn read_log_file(filename: &str) -> Result<String, String> {
    validate_transcript_log_filename(filename)?;
    let chat_root = skilllite_chat_root();
    let transcripts = chat_root.join("transcripts");
    let full_path = transcripts.join(filename);
    if !full_path.starts_with(&chat_root) {
        return Err("Path escape".to_string());
    }
    reject_symlink_components(&transcripts, &full_path)?;
    std::fs::read_to_string(&full_path).map_err(|e| e.to_string())
}

fn load_output_files_from_dir(output_dir: &std::path::Path) -> Vec<String> {
    let mut out = Vec::new();
    if output_dir.exists() {
        collect_output_files_inner(output_dir, output_dir, &mut out);
    }
    sort_newest_first(out)
}

fn load_plan_data(chat_root: &std::path::Path) -> Option<RecentPlan> {
    let plans_dir = chat_root.join("plans");
    if !plans_dir.exists() {
        return None;
    }
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let session_key = "default";

    fn parse_plan_from_file(path: &std::path::Path) -> Option<serde_json::Value> {
        let content = std::fs::read_to_string(path).ok()?;
        match path.extension().and_then(|e| e.to_str()) {
            Some("jsonl") => content
                .lines()
                .rev()
                .find(|l| !l.trim().is_empty())
                .and_then(|l| serde_json::from_str(l).ok()),
            _ => serde_json::from_str(&content).ok(),
        }
    }

    let plan: Option<serde_json::Value> = {
        let jsonl_path = plans_dir.join(format!("{}-{}.jsonl", session_key, today));
        let json_path = plans_dir.join(format!("{}-{}.json", session_key, today));
        if jsonl_path.exists() {
            parse_plan_from_file(&jsonl_path)
        } else if json_path.exists() {
            parse_plan_from_file(&json_path)
        } else {
            let mut candidates: Vec<_> = std::fs::read_dir(&plans_dir)
                .ok()?
                .flatten()
                .filter(|e| {
                    e.path()
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .is_some_and(|n| n.starts_with(session_key))
                })
                .collect();
            candidates.sort_by_key(|e| {
                std::fs::metadata(e.path())
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
            });
            candidates
                .last()
                .and_then(|e| parse_plan_from_file(&e.path()))
        }
    };

    let plan = plan?;
    let task = plan
        .get("task")
        .and_then(|t| t.as_str())
        .unwrap_or("")
        .to_string();
    let steps_arr = plan.get("steps").and_then(|s| s.as_array())?;
    let steps: Vec<PlanStep> = steps_arr
        .iter()
        .map(|s| {
            let id = s.get("id").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
            let desc = s.get("description").and_then(|d| d.as_str()).unwrap_or("");
            let status = s
                .get("status")
                .and_then(|st| st.as_str())
                .unwrap_or("pending");
            PlanStep {
                id: if id > 0 { id } else { 1 },
                description: desc.to_string(),
                completed: status == "completed" || status == "done",
            }
        })
        .collect();
    Some(RecentPlan { task, steps })
}

pub fn load_recent(workspace: Option<String>) -> RecentData {
    let chat_root = skilllite_chat_root();
    let output_dir = workspace_output_dir(workspace.as_deref());

    let root = chat_root.clone();
    let mem_handle = std::thread::spawn(move || {
        if root.exists() {
            load_memory_files(&root)
        } else {
            vec![]
        }
    });

    let out_handle = std::thread::spawn(move || load_output_files_from_dir(&output_dir));

    let root = chat_root.clone();
    let log_handle = std::thread::spawn(move || {
        if root.exists() {
            load_log_files(&root)
        } else {
            vec![]
        }
    });

    let root = chat_root.clone();
    let plan_handle = std::thread::spawn(move || {
        if root.exists() {
            load_plan_data(&root)
        } else {
            None
        }
    });

    let memory_files = mem_handle.join().unwrap_or_default();
    let output_files = out_handle.join().unwrap_or_default();
    let log_files = log_handle.join().unwrap_or_default();
    let plan = plan_handle.join().unwrap_or(None);

    RecentData {
        memory_files,
        output_files,
        log_files,
        plan,
    }
}

pub fn read_output_file(relative_path: &str, workspace: Option<String>) -> Result<String, String> {
    validate_chat_subdir_relative(relative_path)?;
    let base = workspace_output_dir(workspace.as_deref());
    let full_path = base.join(relative_path);
    if !full_path.starts_with(&base) {
        return Err("Path escape".to_string());
    }
    reject_symlink_components(&base, &full_path)?;
    std::fs::read_to_string(&full_path).map_err(|e| e.to_string())
}

pub fn read_output_file_base64(
    relative_path: &str,
    workspace: Option<String>,
) -> Result<String, String> {
    validate_chat_subdir_relative(relative_path)?;
    let base = workspace_output_dir(workspace.as_deref());
    let full_path = base.join(relative_path);
    if !full_path.starts_with(&base) {
        return Err("Path escape".to_string());
    }
    reject_symlink_components(&base, &full_path)?;
    let bytes = std::fs::read(&full_path).map_err(|e| e.to_string())?;
    Ok(base64::engine::general_purpose::STANDARD.encode(bytes))
}

pub fn read_memory_file(relative_path: &str) -> Result<String, String> {
    validate_chat_subdir_relative(relative_path)?;
    let chat_root = skilllite_chat_root();
    let memory_dir = chat_root.join("memory");
    let full_path = memory_dir.join(relative_path);
    if !full_path.starts_with(&chat_root) {
        return Err("Path escape".to_string());
    }
    reject_symlink_components(&memory_dir, &full_path)?;
    std::fs::read_to_string(&full_path).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Serialize)]
pub struct MemoryEntry {
    pub path: String,
    pub title: String,
    pub summary: String,
    pub updated_at: String,
}

pub fn load_memory_summaries() -> Vec<MemoryEntry> {
    let chat_root = skilllite_chat_root();
    let memory_dir = chat_root.join("memory");
    if !memory_dir.exists() {
        return vec![];
    }

    let mut files: Vec<FileWithMtime> = Vec::new();
    collect_md_files(&memory_dir, &memory_dir, &mut files);
    files.sort_by(|a, b| b.1.cmp(&a.1));

    files
        .into_iter()
        .take(30)
        .map(|(rel_path, mtime)| {
            let full_path = memory_dir.join(&rel_path);
            let content = std::fs::read_to_string(&full_path).unwrap_or_default();
            let title = content
                .lines()
                .find(|l| !l.trim().is_empty())
                .map(|l| l.trim_start_matches('#').trim().to_string())
                .unwrap_or_else(|| rel_path.clone());
            let summary: String = content
                .lines()
                .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
                .take(3)
                .collect::<Vec<_>>()
                .join(" ");
            let summary = if summary.chars().count() > 120 {
                format!("{}…", summary.chars().take(120).collect::<String>())
            } else {
                summary
            };

            let updated_secs = mtime
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            MemoryEntry {
                path: rel_path,
                title,
                summary,
                updated_at: format!("{}", updated_secs),
            }
        })
        .collect()
}

fn normalize_path_components(path: &std::path::Path) -> std::path::PathBuf {
    let mut components: Vec<std::path::Component<'_>> = Vec::new();
    for c in path.components() {
        match c {
            std::path::Component::ParentDir => {
                components.pop();
            }
            std::path::Component::CurDir => {}
            other => components.push(other),
        }
    }
    components.iter().collect()
}

/// Canonical workspace root (project root) for path-safe read/write/list.
fn workspace_root_canon(workspace: &str) -> Result<std::path::PathBuf, String> {
    let root = super::paths::resolve_workspace_dir(workspace);
    root.canonicalize()
        .map_err(|e| format!("无效工作区: {}", e))
}

/// Resolve `relative_path` under `workspace_canon` (must stay inside root).
fn resolve_under_workspace(
    workspace_canon: &std::path::Path,
    relative_path: &str,
) -> Result<std::path::PathBuf, String> {
    let rel = relative_path.trim();
    if rel.is_empty() {
        return Err("路径为空".to_string());
    }
    let input = std::path::Path::new(rel);
    let joined = if input.is_absolute() {
        input.to_path_buf()
    } else {
        workspace_canon.join(input)
    };
    let normalized = normalize_path_components(&joined);
    if !normalized.starts_with(workspace_canon) {
        return Err("路径超出工作区范围".to_string());
    }
    reject_symlink_components(workspace_canon, &normalized)?;
    Ok(normalized)
}

fn workspace_write_path_blocked(path: &std::path::Path) -> bool {
    let s = path.to_string_lossy().to_lowercase();
    if s.ends_with(".env") || s.contains("/.env/") || s.contains("\\.env\\") {
        return true;
    }
    if s.contains(".git/config") {
        return true;
    }
    if s.ends_with(".key") || s.ends_with(".pem") {
        return true;
    }
    false
}

/// Write UTF-8 text to a path relative to the workspace root (same discovery as chat / agent).
/// Blocks obvious sensitive paths (.env, .git/config, .key, .pem).
pub fn write_workspace_text_file(
    workspace: &str,
    relative_path: &str,
    content: &str,
) -> Result<(), String> {
    let workspace_canon = workspace_root_canon(workspace)?;
    let normalized = resolve_under_workspace(&workspace_canon, relative_path)?;
    if workspace_write_path_blocked(&normalized) {
        return Err("禁止写入该路径（敏感文件）".to_string());
    }
    std::fs::write(&normalized, content).map_err(|e| e.to_string())
}

/// Read UTF-8 text from a file under the workspace root (same rules as [`write_workspace_text_file`]).
pub fn read_workspace_text_file(workspace: &str, relative_path: &str) -> Result<String, String> {
    let workspace_canon = workspace_root_canon(workspace)?;
    let normalized = resolve_under_workspace(&workspace_canon, relative_path)?;
    if workspace_write_path_blocked(&normalized) {
        return Err("禁止读取该路径（敏感文件）".to_string());
    }
    if normalized.is_dir() {
        return Err("路径是目录".to_string());
    }
    if !normalized.is_file() {
        return Err("文件不存在".to_string());
    }
    let bytes = std::fs::read(&normalized).map_err(|e| e.to_string())?;
    String::from_utf8(bytes)
        .map_err(|_| "该文件不是 UTF-8 文本（可能为二进制），无法在 IDE 中按文本编辑。".to_string())
}

/// Absolute filesystem path for an existing workspace file (for WebView `convertFileSrc` image/video preview).
pub fn resolve_workspace_existing_file_path(
    workspace: &str,
    relative_path: &str,
) -> Result<String, String> {
    let workspace_canon = workspace_root_canon(workspace)?;
    let normalized = resolve_under_workspace(&workspace_canon, relative_path)?;
    if workspace_write_path_blocked(&normalized) {
        return Err("禁止读取该路径（敏感文件）".to_string());
    }
    if normalized.is_dir() {
        return Err("路径是目录".to_string());
    }
    if !normalized.is_file() {
        return Err("文件不存在".to_string());
    }
    Ok(normalized.to_string_lossy().into_owned())
}

/// One node in a shallow workspace walk for the IDE file tree (dirs may be skipped entirely).
#[derive(Debug, Clone, Serialize)]
pub struct WorkspaceListEntry {
    pub relative_path: String,
    pub is_dir: bool,
}

/// Result of [`list_workspace_entries`] for IDE tree (includes cap / depth metadata for UI).
#[derive(Debug, Clone, Serialize)]
pub struct WorkspaceListEntriesPayload {
    pub entries: Vec<WorkspaceListEntry>,
    /// True if listing stopped early due to entry cap or max depth.
    pub truncated: bool,
    pub max_entries: usize,
    pub max_depth: usize,
}

const WORKSPACE_LIST_MAX_DEPTH: usize = 14;
const WORKSPACE_LIST_MAX_ENTRIES: usize = 5000;

fn skip_ide_walk_dir(name: &str) -> bool {
    matches!(
        name,
        ".git"
            | "node_modules"
            | "target"
            | "dist"
            | "build"
            | "__pycache__"
            | ".venv"
            | "venv"
            | ".mypy_cache"
            | ".tox"
            | ".gradle"
            | ".next"
            | ".nuxt"
    )
}

/// macOS / Windows junk files: not useful in the IDE tree and often non-UTF8 if opened as text.
fn skip_ide_list_file(name: &str) -> bool {
    matches!(name, ".DS_Store" | "Thumbs.db")
}

fn walk_workspace_entries(
    root: &std::path::Path,
    dir: &std::path::Path,
    depth: usize,
    out: &mut Vec<WorkspaceListEntry>,
    truncated: &mut bool,
) -> Result<(), String> {
    if depth > WORKSPACE_LIST_MAX_DEPTH {
        *truncated = true;
        return Ok(());
    }
    if out.len() >= WORKSPACE_LIST_MAX_ENTRIES {
        *truncated = true;
        return Ok(());
    }
    if path_is_symlink(dir) {
        return Ok(());
    }
    let read = match std::fs::read_dir(dir) {
        Ok(read) => read,
        Err(e) => {
            // macOS may return EPERM for system-protected folders under a workspace.
            // Skip inaccessible nodes so IDE tree remains usable for the rest.
            if matches!(
                e.kind(),
                std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::NotFound
            ) {
                *truncated = true;
                return Ok(());
            }
            return Err(e.to_string());
        }
    };
    let mut entries: Vec<_> = read.filter_map(|e| e.ok()).collect();
    entries.sort_by_key(|e| e.file_name());

    for e in entries {
        if out.len() >= WORKSPACE_LIST_MAX_ENTRIES {
            *truncated = true;
            break;
        }
        if entry_is_symlink(&e) {
            continue;
        }
        let path = e.path();
        let name = e.file_name();
        let name_s = name.to_string_lossy();
        if path.is_dir() && skip_ide_walk_dir(name_s.as_ref()) {
            continue;
        }
        let rel = match path.strip_prefix(root) {
            Ok(r) => r,
            Err(_) => continue,
        };
        let rel_str = rel.to_string_lossy().replace('\\', "/");
        if rel_str.is_empty() || rel_str.ends_with('/') {
            continue;
        }
        if path.is_file() && skip_ide_list_file(name_s.as_ref()) {
            continue;
        }
        if workspace_write_path_blocked(&path) {
            continue;
        }
        let is_dir = path.is_dir();
        out.push(WorkspaceListEntry {
            relative_path: rel_str,
            is_dir,
        });
        if is_dir {
            if let Err(e) = walk_workspace_entries(root, &path, depth + 1, out, truncated) {
                // Do not fail the whole listing because one subtree is not readable.
                if e.to_lowercase().contains("operation not permitted")
                    || e.to_lowercase().contains("permission denied")
                {
                    *truncated = true;
                    continue;
                }
                return Err(e);
            }
        }
    }
    Ok(())
}

/// List files and directories under the workspace root for IDE navigation (skips heavy dirs).
pub fn list_workspace_entries(workspace: &str) -> Result<WorkspaceListEntriesPayload, String> {
    let root = workspace_root_canon(workspace)?;
    let mut out = Vec::new();
    let mut truncated = false;
    walk_workspace_entries(&root, &root, 0, &mut out, &mut truncated)?;
    out.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
    if out.len() >= WORKSPACE_LIST_MAX_ENTRIES {
        truncated = true;
    }
    Ok(WorkspaceListEntriesPayload {
        entries: out,
        truncated,
        max_entries: WORKSPACE_LIST_MAX_ENTRIES,
        max_depth: WORKSPACE_LIST_MAX_DEPTH,
    })
}

#[cfg(test)]
mod workspace_path_tests {
    use super::*;

    #[test]
    fn resolve_rejects_parent_escape() {
        let tmp = std::env::temp_dir().join(format!("skilllite_ws_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let canon = tmp.canonicalize().unwrap();
        let joined = canon.join("inside.txt");
        std::fs::write(&joined, "x").unwrap();
        let err = resolve_under_workspace(&canon, "../..").unwrap_err();
        assert!(err.contains("超出") || err.contains("范围"), "{}", err);
    }

    #[test]
    fn list_workspace_entries_empty_dir_not_truncated() {
        let tmp = std::env::temp_dir().join(format!("skilllite_ws_list_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let ws = tmp.to_string_lossy().into_owned();
        let got = list_workspace_entries(&ws).unwrap();
        assert!(!got.truncated);
        assert!(got.entries.is_empty());
        assert_eq!(got.max_entries, WORKSPACE_LIST_MAX_ENTRIES);
        assert_eq!(got.max_depth, WORKSPACE_LIST_MAX_DEPTH);
    }

    #[test]
    fn resolve_existing_file_path_returns_absolute() {
        let tmp =
            std::env::temp_dir().join(format!("skilllite_resolve_path_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(tmp.join("preview.png"), b"x").unwrap();
        let ws = tmp.to_string_lossy().into_owned();
        let got = resolve_workspace_existing_file_path(&ws, "preview.png").unwrap();
        let p = std::path::Path::new(&got);
        assert!(p.is_absolute(), "{}", got);
        assert!(p.is_file(), "{}", got);
    }

    #[test]
    fn list_workspace_entries_omits_ds_store_and_thumbs_db() {
        let tmp = std::env::temp_dir().join(format!("skilllite_ws_junk_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(tmp.join(".DS_Store"), [0u8, 1, 2, 255]).unwrap();
        std::fs::write(tmp.join("Thumbs.db"), [1u8, 2, 3]).unwrap();
        std::fs::write(tmp.join("readme.txt"), "ok").unwrap();
        let ws = tmp.to_string_lossy().into_owned();
        let got = list_workspace_entries(&ws).unwrap();
        let paths: Vec<_> = got
            .entries
            .iter()
            .map(|e| e.relative_path.as_str())
            .collect();
        assert!(paths.contains(&"readme.txt"), "{:?}", paths);
        assert!(
            !paths.iter().any(|p| p.ends_with(".DS_Store")),
            "unexpected: {:?}",
            paths
        );
        assert!(
            !paths.iter().any(|p| p.ends_with("Thumbs.db")),
            "unexpected: {:?}",
            paths
        );
    }

    #[test]
    fn read_workspace_text_file_invalid_utf8_returns_stable_message() {
        let tmp = std::env::temp_dir().join(format!("skilllite_ws_utf8_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(tmp.join("bad.bin"), [0xC0u8, 0xAF]).unwrap();
        let ws = tmp.to_string_lossy().into_owned();
        let err = read_workspace_text_file(&ws, "bad.bin").unwrap_err();
        assert!(
            err.contains("UTF-8") || err.contains("utf-8"),
            "unexpected: {}",
            err
        );
        assert!(
            !err.to_lowercase().contains("stream"),
            "should not leak raw std message: {}",
            err
        );
    }

    #[test]
    fn explicit_workspace_does_not_float_to_parent_skill_root() {
        let base =
            std::env::temp_dir().join(format!("skilllite_ws_explicit_root_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let parent = base.join("parent");
        let child = parent.join("test");
        std::fs::create_dir_all(parent.join("skills")).unwrap();
        std::fs::create_dir_all(&child).unwrap();
        std::fs::write(child.join("only-in-child.txt"), "x").unwrap();
        std::fs::write(parent.join("only-in-parent.txt"), "x").unwrap();

        let ws = child.to_string_lossy().into_owned();
        let got = list_workspace_entries(&ws).unwrap();
        let paths: Vec<_> = got
            .entries
            .iter()
            .map(|e| e.relative_path.as_str())
            .collect();
        assert!(paths.contains(&"only-in-child.txt"), "{:?}", paths);
        assert!(!paths.contains(&"only-in-parent.txt"), "{:?}", paths);
    }

    #[test]
    fn write_and_read_workspace_keeps_non_ascii_filename() {
        let tmp = std::env::temp_dir().join(format!(
            "skilllite_ws_unicode_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let ws = tmp.to_string_lossy().into_owned();
        let body = "保留 中文 😀";
        write_workspace_text_file(&ws, "报告.md", body).unwrap();
        write_workspace_text_file(&ws, "报告.md", body).unwrap();
        assert_eq!(read_workspace_text_file(&ws, "报告.md").unwrap(), body);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[cfg(unix)]
    #[test]
    fn write_and_read_workspace_refuse_symlink_file() {
        let tmp = std::env::temp_dir().join(format!(
            "skilllite_ws_symlink_file_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        let outside = tmp.join("outside.txt");
        let ws_dir = tmp.join("ws");
        std::fs::create_dir_all(&ws_dir).unwrap();
        std::fs::write(&outside, "secret-保留").unwrap();
        std::os::unix::fs::symlink(&outside, ws_dir.join("leak")).unwrap();
        let ws = ws_dir.to_string_lossy().into_owned();

        let write_err = write_workspace_text_file(&ws, "leak", "pwned").unwrap_err();
        assert!(write_err.contains("符号链接"), "{write_err}");
        assert_eq!(std::fs::read_to_string(&outside).unwrap(), "secret-保留");

        let read_err = read_workspace_text_file(&ws, "leak").unwrap_err();
        assert!(read_err.contains("符号链接"), "{read_err}");
        assert!(!read_err.contains("secret-保留"), "{read_err}");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[cfg(unix)]
    #[test]
    fn write_workspace_text_file_refuses_symlink_directory() {
        let tmp = std::env::temp_dir().join(format!(
            "skilllite_ws_symlink_dir_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        let outside_dir = tmp.join("outside");
        std::fs::create_dir_all(&outside_dir).unwrap();
        let secret = outside_dir.join("secret.md");
        std::fs::write(&secret, "保留 中文 😀").unwrap();
        let ws_dir = tmp.join("ws");
        std::fs::create_dir_all(&ws_dir).unwrap();
        std::os::unix::fs::symlink(&outside_dir, ws_dir.join("sub")).unwrap();
        let ws = ws_dir.to_string_lossy().into_owned();

        let err = write_workspace_text_file(&ws, "sub/secret.md", "pwned").unwrap_err();
        assert!(err.contains("符号链接"), "{err}");
        assert_eq!(std::fs::read_to_string(&secret).unwrap(), "保留 中文 😀");

        let read_err = read_workspace_text_file(&ws, "sub/secret.md").unwrap_err();
        assert!(read_err.contains("符号链接"), "{read_err}");
        assert!(!read_err.contains("保留"), "{read_err}");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[cfg(unix)]
    #[test]
    fn list_workspace_entries_skips_symlink_paths() {
        let tmp = std::env::temp_dir().join(format!(
            "skilllite_ws_symlink_list_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        let outside = tmp.join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("secret.md"), "secret-保留").unwrap();
        let ws_dir = tmp.join("ws");
        std::fs::create_dir_all(&ws_dir).unwrap();
        std::fs::write(ws_dir.join("real.txt"), "ok").unwrap();
        std::os::unix::fs::symlink(&outside, ws_dir.join("sub")).unwrap();
        std::os::unix::fs::symlink(outside.join("secret.md"), ws_dir.join("leak.md")).unwrap();

        let got = list_workspace_entries(&ws_dir.to_string_lossy()).unwrap();
        let paths: Vec<_> = got
            .entries
            .iter()
            .map(|e| e.relative_path.as_str())
            .collect();
        assert!(paths.contains(&"real.txt"), "{paths:?}");
        assert!(
            !paths
                .iter()
                .any(|p| p.contains("secret") || *p == "sub" || *p == "leak.md"),
            "{paths:?}"
        );
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[cfg(unix)]
    #[test]
    fn read_output_file_refuses_symlink_file_and_directory() {
        let tmp = std::env::temp_dir().join(format!(
            "skilllite_ws_output_symlink_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let outside = tmp.join("outside.txt");
        std::fs::write(&outside, "secret-保留").unwrap();
        let project = tmp.join("project");
        std::fs::create_dir_all(project.join("output")).unwrap();
        std::os::unix::fs::symlink(&outside, project.join("output").join("leak.txt")).unwrap();
        let ws = project.to_string_lossy().into_owned();

        let err = read_output_file("leak.txt", Some(ws.clone())).unwrap_err();
        assert!(err.contains("符号链接"), "{err}");
        assert!(!err.contains("secret-保留"), "{err}");
        assert_eq!(std::fs::read_to_string(&outside).unwrap(), "secret-保留");

        let outside_dir = tmp.join("outside-dir");
        std::fs::create_dir_all(&outside_dir).unwrap();
        std::fs::write(outside_dir.join("secret.md"), "secret-保留").unwrap();
        let linked = tmp.join("linked-project");
        std::fs::create_dir_all(&linked).unwrap();
        std::os::unix::fs::symlink(&outside_dir, linked.join("output")).unwrap();
        let err =
            read_output_file("secret.md", Some(linked.to_string_lossy().into_owned())).unwrap_err();
        assert!(err.contains("符号链接"), "{err}");
        assert_eq!(
            std::fs::read_to_string(outside_dir.join("secret.md")).unwrap(),
            "secret-保留"
        );
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
