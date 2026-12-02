//! Memory tools for the agent: search, write, list.
//!
//! Wraps the executor-layer `executor::memory` module to provide
//! agent-facing memory tools (memory_search, memory_write, memory_list).
//! With `memory_vector` feature: semantic search via sqlite-vec.
//! Ported from Python `extensions/memory.py`.

use crate::error::bail;
use crate::Result;
use anyhow::Context;
use rusqlite::Connection;
use serde_json::json;
use std::path::{Path, PathBuf};

use crate::types::{FunctionDef, ToolDefinition, ToolResult};

use super::registry::{MemoryVectorContext, RegisteredTool, ToolCapability, ToolHandler};

// ─── Tool definitions ───────────────────────────────────────────────────────

/// Get memory tool definitions for the LLM.
pub fn get_memory_tool_definitions() -> Vec<ToolDefinition> {
    let search_desc = "Search the agent's memory. Use keywords or natural language. \
        Returns relevant memory chunks ranked by relevance.";
    vec![
        ToolDefinition {
            tool_type: "function".to_string(),
            function: FunctionDef {
                name: "memory_search".to_string(),
                description: search_desc.to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "query": {
                            "type": "string",
                            "description": "Search query (keywords or natural language)"
                        },
                        "limit": {
                            "type": "integer",
                            "description": "Maximum number of results (default: 10)"
                        }
                    },
                    "required": ["query"]
                }),
            },
        },
        ToolDefinition {
            tool_type: "function".to_string(),
            function: FunctionDef {
                name: "memory_write".to_string(),
                description: "Store information in the agent's memory for future \
                    retrieval. Use this to save user preferences, conversation \
                    summaries, or any information that should persist across sessions."
                    .to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "rel_path": {
                            "type": "string",
                            "description": "Relative path within memory directory (e.g. 'preferences/theme.md')"
                        },
                        "content": {
                            "type": "string",
                            "description": "Content to store (markdown format recommended)"
                        },
                        "append": {
                            "type": "boolean",
                            "description": "If true, append to existing file instead of overwriting. Default: false."
                        }
                    },
                    "required": ["rel_path", "content"]
                }),
            },
        },
        ToolDefinition {
            tool_type: "function".to_string(),
            function: FunctionDef {
                name: "memory_list".to_string(),
                description: "List all memory files stored by the agent.".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {},
                    "required": []
                }),
            },
        },
    ]
}

/// Memory tools paired with capability requirements and handlers.
pub fn get_memory_tools() -> Vec<RegisteredTool> {
    get_memory_tool_definitions()
        .into_iter()
        .map(|definition| {
            let capabilities = match definition.function.name.as_str() {
                "memory_write" => vec![ToolCapability::MemoryWrite],
                _ => Vec::new(),
            };
            RegisteredTool::new(definition, capabilities, ToolHandler::Memory)
        })
        .collect()
}

// ─── Tool execution ─────────────────────────────────────────────────────────

/// Execute a memory tool.
/// Memory is stored in ~/.skilllite/chat/memory, not the workspace.
/// When enable_vector and embed_ctx are set, uses semantic search and indexes embeddings.
pub async fn execute_memory_tool(
    tool_name: &str,
    arguments: &str,
    _workspace: &Path,
    agent_id: &str,
    enable_vector: bool,
    embed_ctx: Option<&MemoryVectorContext<'_>>,
) -> ToolResult {
    // Load sqlite-vec extension BEFORE opening any connection. sqlite3_auto_extension
    // only affects new connections; connections opened before this call won't have vec0.
    #[cfg(feature = "memory_vector")]
    if enable_vector {
        skilllite_executor::memory::ensure_vec_extension_loaded();
    }

    let args: serde_json::Value = match serde_json::from_str(arguments) {
        Ok(v) => v,
        Err(e) => {
            return ToolResult {
                tool_call_id: String::new(),
                tool_name: tool_name.to_string(),
                content: format!("Invalid arguments JSON: {}", e),
                is_error: true,
                counts_as_failure: true,
            };
        }
    };

    let mem_root = skilllite_executor::chat_root();
    let result = match tool_name {
        "memory_search" => {
            execute_memory_search(&args, &mem_root, agent_id, enable_vector, embed_ctx).await
        }
        "memory_write" => {
            execute_memory_write(&args, &mem_root, agent_id, enable_vector, embed_ctx).await
        }
        "memory_list" => execute_memory_list(&mem_root),
        _ => Err(crate::Error::validation(format!(
            "Unknown memory tool: {}",
            tool_name
        ))),
    };

    match result {
        Ok(content) => ToolResult {
            tool_call_id: String::new(),
            tool_name: tool_name.to_string(),
            content,
            is_error: false,
            counts_as_failure: false,
        },
        Err(e) => ToolResult {
            tool_call_id: String::new(),
            tool_name: tool_name.to_string(),
            content: format!("Error: {}", e),
            is_error: true,
            counts_as_failure: true,
        },
    }
}

/// Search memory. Uses vector search when enable_vector and embed_ctx are set.
#[allow(unused_variables)]
async fn execute_memory_search(
    args: &serde_json::Value,
    chat_root: &Path,
    agent_id: &str,
    enable_vector: bool,
    embed_ctx: Option<&MemoryVectorContext<'_>>,
) -> Result<String> {
    let query = args
        .get("query")
        .and_then(|v| v.as_str())
        .context("'query' is required")?;
    let limit = args.get("limit").and_then(|v| v.as_i64()).unwrap_or(10);

    let idx_path = skilllite_executor::memory::index_path(chat_root, agent_id);
    if !idx_path.exists() {
        return Ok("No memory index found. Memory is empty.".to_string());
    }

    let conn = Connection::open(&idx_path).context("Failed to open memory index")?;
    skilllite_executor::memory::ensure_index(&conn)?;

    #[cfg(feature = "memory_vector")]
    let use_vec =
        enable_vector && embed_ctx.is_some() && skilllite_executor::memory::has_vec_index(&conn);

    #[cfg(not(feature = "memory_vector"))]
    let use_vec = false;

    let hits = if use_vec {
        #[cfg(feature = "memory_vector")]
        {
            let ctx = embed_ctx.context("embed_ctx disappeared despite is_some() check")?;
            let embeddings = ctx
                .client
                .embed(
                    &ctx.embed_config.model,
                    &[query],
                    Some(&ctx.embed_config.api_base),
                    Some(&ctx.embed_config.api_key),
                )
                .await
                .context("Embedding API failed")?;
            let query_emb = embeddings.first().context("No embedding returned")?;
            skilllite_executor::memory::ensure_vec0_table(&conn, ctx.embed_config.dimension)?;
            skilllite_executor::memory::search_vec(&conn, query_emb, limit)?
        }
        #[cfg(not(feature = "memory_vector"))]
        {
            unreachable!()
        }
    } else {
        skilllite_executor::memory::search_bm25(&conn, query, limit)?
    };

    if hits.is_empty() {
        return Ok(format!("No results found for query: '{}'", query));
    }

    let mut result = format!("Found {} results for '{}':\n\n", hits.len(), query);
    for (i, hit) in hits.iter().enumerate() {
        result.push_str(&format!(
            "--- Result {} (file: {}, score: {:.2}) ---\n{}\n\n",
            i + 1,
            hit.path,
            hit.score,
            hit.content
        ));
    }
    Ok(result)
}

/// Write content to memory and index for BM25 + vector (when enabled).
#[allow(unused_variables)]
async fn execute_memory_write(
    args: &serde_json::Value,
    chat_root: &Path,
    agent_id: &str,
    enable_vector: bool,
    embed_ctx: Option<&MemoryVectorContext<'_>>,
) -> Result<String> {
    let rel_path = args
        .get("rel_path")
        .and_then(|v| v.as_str())
        .context("'rel_path' is required")?;
    let content = args
        .get("content")
        .and_then(|v| v.as_str())
        .context("'content' is required")?;
    let append = args
        .get("append")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let memory_dir = chat_root.join("memory");
    let (file_path, rel_path) = resolve_memory_write_path(&memory_dir, rel_path)?;

    // Create parent directories
    if let Some(parent) = file_path.parent() {
        skilllite_fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
    }

    // Write or append
    let final_content = if append && file_path.exists() {
        let existing = skilllite_fs::read_file(&file_path).unwrap_or_default();
        format!("{}\n\n{}", existing, content)
    } else {
        content.to_string()
    };

    skilllite_fs::write_file(&file_path, &final_content)
        .with_context(|| format!("Failed to write memory file: {}", file_path.display()))?;

    // Index for BM25 (always)
    let idx_path = skilllite_executor::memory::index_path(chat_root, agent_id);
    if let Some(parent) = idx_path.parent() {
        skilllite_fs::create_dir_all(parent)?;
    }
    let conn = Connection::open(&idx_path).context("Failed to open memory index")?;
    skilllite_executor::memory::ensure_index(&conn)?;
    skilllite_executor::memory::index_file(&conn, &rel_path, &final_content)?;

    // Index for vector when enabled
    #[cfg(feature = "memory_vector")]
    if enable_vector {
        if let Some(ctx) = embed_ctx {
            let chunks = skilllite_executor::memory::chunk_content_for_embed(&final_content);
            if !chunks.is_empty() {
                let texts: Vec<&str> = chunks.iter().map(|s| s.as_str()).collect();
                match ctx
                    .client
                    .embed(
                        &ctx.embed_config.model,
                        &texts,
                        Some(&ctx.embed_config.api_base),
                        Some(&ctx.embed_config.api_key),
                    )
                    .await
                {
                    Ok(embeddings) if embeddings.len() == chunks.len() => {
                        skilllite_executor::memory::ensure_vec0_table(
                            &conn,
                            ctx.embed_config.dimension,
                        )?;
                        skilllite_executor::memory::index_file_vec(
                            &conn,
                            &rel_path,
                            &chunks,
                            &embeddings,
                        )?;
                    }
                    Ok(_) => {
                        tracing::warn!("Embedding count mismatch, skipping vector index");
                    }
                    Err(e) => {
                        tracing::warn!("Embedding failed, BM25 index only: {}", e);
                    }
                }
            }
        }
    }

    Ok(format!(
        "Successfully wrote {} chars to memory://{}",
        final_content.len(),
        rel_path
    ))
}

/// List all memory files.
fn execute_memory_list(chat_root: &Path) -> Result<String> {
    let memory_dir = chat_root.join("memory");
    if !memory_dir.exists() {
        return Ok("Memory directory is empty (no files stored yet).".to_string());
    }

    let mut files = Vec::new();
    collect_memory_files(&memory_dir, &memory_dir, &mut files)?;

    if files.is_empty() {
        return Ok("Memory directory exists but contains no .md files.".to_string());
    }

    let mut result = format!("Memory files ({}):\n", files.len());
    for f in &files {
        result.push_str(&format!("  - {}\n", f));
    }
    Ok(result)
}

/// Recursively collect .md files in memory directory (skip .sqlite files).
fn collect_memory_files(base: &Path, current: &Path, files: &mut Vec<String>) -> Result<()> {
    if !current.is_dir() {
        return Ok(());
    }
    for (path, is_dir) in skilllite_fs::read_dir(current)? {
        if is_dir {
            collect_memory_files(base, &path, files)?;
        } else if path.extension().is_some_and(|ext| ext == "md") {
            if let Ok(rel) = path.strip_prefix(base) {
                files.push(rel.to_string_lossy().to_string());
            }
        }
    }
    Ok(())
}

// ─── Memory context for chat sessions ───────────────────────────────────────

/// Build memory context by searching for relevant memories (BM25).
/// Returns a context string to inject into the system prompt, or None if empty.
/// Vector search for build_memory_context can be added later (requires async).
pub fn build_memory_context(
    _workspace: &Path,
    agent_id: &str,
    user_message: &str,
) -> Option<String> {
    let chat_root = skilllite_executor::chat_root();
    let idx_path = skilllite_executor::memory::index_path(&chat_root, agent_id);
    if !idx_path.exists() {
        return None;
    }

    let conn = match Connection::open(&idx_path) {
        Ok(c) => c,
        Err(_) => return None,
    };
    if skilllite_executor::memory::ensure_index(&conn).is_err() {
        return None;
    }

    let hits = match skilllite_executor::memory::search_bm25(&conn, user_message, 5) {
        Ok(h) => h,
        Err(_) => return None,
    };

    if hits.is_empty() {
        return None;
    }

    let mut context = String::from("\n\n## Relevant Memory Context\n\n");
    for hit in &hits {
        let truncated: String = hit.content.chars().take(500).collect();
        context.push_str(&format!("**[{}]**: {}\n\n", hit.path, truncated));
    }

    Some(context)
}

// ─── Evolution knowledge index ───────────────────────────────────────────────

fn evolution_index_skip_rel_path(rel: &str) -> bool {
    if rel == "evolution/INDEX.md" {
        return true;
    }
    matches!(
        rel,
        "evolution/entities.md"
            | "evolution/relations.md"
            | "evolution/episodes.md"
            | "evolution/preferences.md"
            | "evolution/patterns.md"
    )
}

fn collect_evolution_md_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) -> Result<()> {
    if !dir.exists() {
        return Ok(());
    }
    for (path, is_dir) in skilllite_fs::read_dir(dir)? {
        if is_dir {
            collect_evolution_md_files(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
    Ok(())
}

/// Re-index everything under `memory/evolution/` into FTS (except navigation `INDEX.md` and
/// per-dimension `*.md` indexes). Removes stale `evolution/*` rows first so deleted shards
/// disappear from search. Call after memory evolution writes shards.
pub fn index_evolution_knowledge(chat_root: &Path, agent_id: &str) -> Result<()> {
    let evolution_dir = chat_root.join("memory").join("evolution");
    if !evolution_dir.exists() {
        return Ok(());
    }

    let mut files = Vec::new();
    collect_evolution_md_files(&evolution_dir, &mut files)?;
    files.sort();
    let file_count = files.len();

    let memory_root = chat_root.join("memory");
    let idx_path = skilllite_executor::memory::index_path(chat_root, agent_id);
    if let Some(parent) = idx_path.parent() {
        skilllite_fs::create_dir_all(parent)?;
    }
    let conn = Connection::open(&idx_path).context("Failed to open memory index")?;
    skilllite_executor::memory::ensure_index(&conn)?;

    conn.execute("DELETE FROM memory_fts WHERE path LIKE 'evolution/%'", [])
        .context("Failed to clear evolution FTS paths")?;

    for path in files {
        let rel = path
            .strip_prefix(&memory_root)
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        if evolution_index_skip_rel_path(&rel) {
            continue;
        }
        let content = skilllite_fs::read_file(&path).unwrap_or_default();
        if content.trim().is_empty() {
            continue;
        }
        skilllite_executor::memory::index_file(&conn, &rel, &content)?;
    }

    tracing::debug!(
        "Re-indexed memory/evolution into FTS ({} files under evolution/, navigational md skipped)",
        file_count
    );
    Ok(())
}

// ─── EVO-1: Structured experience writing ───────────────────────────────────

/// Write a structured experience entry to memory (e.g. tool effectiveness, task pattern).
/// Creates or appends to a topic-specific file under `memory/evolution/`.
/// Used by the evolution engine to persist aggregated insights.
#[allow(dead_code)]
pub fn write_structured_experience(
    chat_root: &Path,
    agent_id: &str,
    topic: &str,
    content: &str,
) -> Result<()> {
    let memory_dir = chat_root.join("memory").join("evolution");
    skilllite_fs::create_dir_all(&memory_dir)?;

    let file_path = memory_dir.join(format!("{}.md", topic));
    let final_content = if file_path.exists() {
        let existing = skilllite_fs::read_file(&file_path).unwrap_or_default();
        format!("{}\n\n{}", existing, content)
    } else {
        content.to_string()
    };
    skilllite_fs::write_file(&file_path, &final_content)?;

    // Re-index for BM25 search
    let idx_path = skilllite_executor::memory::index_path(chat_root, agent_id);
    if let Some(parent) = idx_path.parent() {
        skilllite_fs::create_dir_all(parent)?;
    }
    if let Ok(conn) = Connection::open(&idx_path) {
        let _ = skilllite_executor::memory::ensure_index(&conn).and_then(|_| {
            let rel = format!("evolution/{}.md", topic);
            skilllite_executor::memory::index_file(&conn, &rel, &final_content)
        });
    }

    Ok(())
}

/// Rebuild BM25 FTS entries for memory markdown files already on disk.
pub fn reindex_memory_markdown_files(
    chat_root: &Path,
    agent_id: &str,
    rel_paths: &[String],
) -> Result<Vec<String>> {
    Ok(skilllite_executor::memory::reindex_memory_markdown_files(
        chat_root, agent_id, rel_paths,
    )?)
}

// ─── Path helpers ───────────────────────────────────────────────────────────

/// Resolve `rel_path` to a regular file inside `memory_dir`.
///
/// `..` is removed lexically before any filesystem access, then every existing
/// component is rejected when it is a symlink. The returned path is the
/// canonical memory root joined with that normalized relative path, so a
/// symlink cannot redirect the write.
fn resolve_memory_write_path(memory_dir: &Path, rel_path: &str) -> Result<(PathBuf, String)> {
    if rel_path.contains('\0') {
        bail!("Path escapes memory directory: {}", rel_path);
    }
    let raw = Path::new(rel_path);
    if raw.is_absolute() {
        bail!("Path escapes memory directory: {}", rel_path);
    }
    let normalized = normalize_memory_path(&memory_dir.join(raw));
    if !normalized.starts_with(memory_dir) {
        bail!("Path escapes memory directory: {}", rel_path);
    }
    let relative = normalized.strip_prefix(memory_dir).map_err(|_| {
        crate::Error::validation(format!("Path escapes memory directory: {rel_path}"))
    })?;
    if relative.as_os_str().is_empty() {
        bail!("Path escapes memory directory: {}", rel_path);
    }

    match std::fs::symlink_metadata(memory_dir) {
        Ok(meta) if meta.file_type().is_symlink() || !meta.is_dir() => {
            bail!("Path escapes memory directory: {}", rel_path);
        }
        Ok(_) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            skilllite_fs::create_dir_all(memory_dir)?;
        }
        Err(err) => return Err(err.into()),
    }

    let root = std::fs::canonicalize(memory_dir).with_context(|| {
        format!(
            "Failed to resolve memory directory: {}",
            memory_dir.display()
        )
    })?;
    let mut cursor = root.clone();
    let parts: Vec<_> = relative.components().collect();
    for (index, component) in parts.iter().enumerate() {
        let std::path::Component::Normal(part) = component else {
            bail!("Path escapes memory directory: {}", rel_path);
        };
        cursor.push(part);
        let is_last = index + 1 == parts.len();
        match std::fs::symlink_metadata(&cursor) {
            Ok(meta) if meta.file_type().is_symlink() => {
                bail!("Path escapes memory directory: {}", rel_path);
            }
            Ok(meta) if meta.is_dir() && is_last => {
                bail!("Path escapes memory directory: {}", rel_path);
            }
            Ok(meta) if !meta.is_dir() && !is_last => {
                bail!("Path escapes memory directory: {}", rel_path);
            }
            Ok(_) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                let parent = cursor.parent().ok_or_else(|| {
                    crate::Error::validation(format!("Path escapes memory directory: {rel_path}"))
                })?;
                let parent_real = std::fs::canonicalize(parent).with_context(|| {
                    format!("Failed to resolve memory parent: {}", parent.display())
                })?;
                if !parent_real.starts_with(&root) {
                    bail!("Path escapes memory directory: {}", rel_path);
                }
                return Ok((root.join(relative), memory_rel_key(relative)));
            }
            Err(err) => return Err(err.into()),
        }
    }

    let real = std::fs::canonicalize(&cursor)
        .with_context(|| format!("Failed to resolve memory file: {}", cursor.display()))?;
    if !real.starts_with(&root) {
        bail!("Path escapes memory directory: {}", rel_path);
    }
    Ok((cursor, memory_rel_key(relative)))
}

fn memory_rel_key(relative: &Path) -> String {
    relative
        .components()
        .filter_map(|component| match component {
            std::path::Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

/// Normalize a path by resolving `.` and `..` components without filesystem access.
fn normalize_memory_path(path: &Path) -> std::path::PathBuf {
    let mut components = Vec::new();
    for component in path.components() {
        match component {
            std::path::Component::ParentDir => {
                components.pop();
            }
            std::path::Component::CurDir => {}
            other => components.push(other),
        }
    }
    components.iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;

    fn write_args(rel_path: &str, content: &str) -> serde_json::Value {
        json!({
            "rel_path": rel_path,
            "content": content
        })
    }

    #[tokio::test]
    async fn memory_write_stores_unicode_notes_inside_memory() {
        let root = tempfile::tempdir().unwrap();
        let result = execute_memory_write(
            &write_args("偏好/主题.md", "保留 中文 😀"),
            root.path(),
            "default",
            false,
            None,
        )
        .await
        .unwrap();
        assert!(result.contains("偏好/主题.md"));
        assert_eq!(
            fs::read_to_string(root.path().join("memory/偏好/主题.md")).unwrap(),
            "保留 中文 😀"
        );
    }

    #[tokio::test]
    async fn memory_write_rejects_parent_directory_escape() {
        let root = tempfile::tempdir().unwrap();
        let err = execute_memory_write(
            &write_args("../../escaped.md", "pwned"),
            root.path(),
            "default",
            false,
            None,
        )
        .await
        .unwrap_err();
        assert!(err.to_string().contains("Path escapes memory directory"));
        assert!(!root.path().join("escaped.md").exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn memory_write_does_not_follow_a_symlink_file() {
        let root = tempfile::tempdir().unwrap();
        let memory = root.path().join("memory");
        fs::create_dir_all(&memory).unwrap();
        let outside = root.path().join("outside.txt");
        fs::write(&outside, "保留 中文").unwrap();
        std::os::unix::fs::symlink(&outside, memory.join("leak")).unwrap();

        let result = execute_memory_write(
            &write_args("leak", "pwned"),
            root.path(),
            "default",
            false,
            None,
        )
        .await;
        assert!(
            result.is_err(),
            "symlink file write must fail, got {result:?}"
        );
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Path escapes memory directory"));
        assert_eq!(fs::read_to_string(&outside).unwrap(), "保留 中文");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn memory_write_does_not_follow_a_symlink_directory() {
        let root = tempfile::tempdir().unwrap();
        let memory = root.path().join("memory");
        fs::create_dir_all(&memory).unwrap();
        let outside = root.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, memory.join("sub")).unwrap();

        let result = execute_memory_write(
            &write_args("sub/secret.md", "pwned"),
            root.path(),
            "default",
            false,
            None,
        )
        .await;
        assert!(
            result.is_err(),
            "symlink directory write must fail, got {result:?}"
        );
        assert!(!outside.join("secret.md").exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn memory_write_lexical_dotdot_does_not_escape_through_a_symlink() {
        let root = tempfile::tempdir().unwrap();
        let memory = root.path().join("memory");
        fs::create_dir_all(&memory).unwrap();
        let outside = root.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, memory.join("sub")).unwrap();

        let result = execute_memory_write(
            &write_args("sub/../escaped.md", "pwned"),
            root.path(),
            "default",
            false,
            None,
        )
        .await;
        assert!(
            !root.path().join("escaped.md").exists(),
            "lexical .. through a symlink wrote outside memory: {result:?}"
        );
        if let Ok(message) = &result {
            assert!(
                message.contains("escaped.md") || message.contains("memory"),
                "{message}"
            );
        }
        assert_eq!(
            fs::read_to_string(memory.join("escaped.md")).expect("normalized write stays inside"),
            "pwned"
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn memory_write_rejects_a_symlinked_memory_directory() {
        let root = tempfile::tempdir().unwrap();
        let outside = root.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, root.path().join("memory")).unwrap();

        let result = execute_memory_write(
            &write_args("notes.md", "pwned"),
            root.path(),
            "default",
            false,
            None,
        )
        .await;
        assert!(
            result.is_err(),
            "symlinked memory directory must fail, got {result:?}"
        );
        assert!(!outside.join("notes.md").exists());
    }
}
