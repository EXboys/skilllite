//! Chat data read tools: chat_history, chat_plan, update_task_plan definition.

use crate::Result;
use serde_json::{json, Value};
use std::path::PathBuf;

use crate::types::{FunctionDef, ToolDefinition};

// ─── Tool definitions ───────────────────────────────────────────────────────

pub(super) fn tool_definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition {
            tool_type: "function".to_string(),
            function: FunctionDef {
                name: "chat_history".to_string(),
                description: "Read chat history from the session. Use when the user asks to view, summarize, or analyze past conversations. Returns messages in chronological order. The transcript may contain [compaction] entries — these are summaries from /compact (history compression). To analyze /compact effect, read the transcript and find the [compaction] block.".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "date": {
                            "type": "string",
                            "description": "Optional. Date to read, exactly YYYY-MM-DD or YYYYMMDD. Any other text is rejected. If omitted, returns all available history. For 昨天/yesterday, use (today - 1 day). Check system prompt for current date."
                        },
                        "session_key": {
                            "type": "string",
                            "description": "Optional. Use the session_key from system prompt (default: 'default'). One name with no slashes or '..'. For current interactive chat, use that value; do NOT use 'memory' — that is a different concept."
                        }
                    },
                    "required": []
                }),
            },
        },
        ToolDefinition {
            tool_type: "function".to_string(),
            function: FunctionDef {
                name: "chat_plan".to_string(),
                description: "Read the task plan for a session. Use when the user asks about today's plan, task status, or what was planned.".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "date": {
                            "type": "string",
                            "description": "Optional. Date, exactly YYYY-MM-DD or YYYYMMDD. Any other text is rejected. Default: today."
                        },
                        "session_key": {
                            "type": "string",
                            "description": "Optional. Session key (default: 'default'). One name with no slashes or '..'."
                        }
                    },
                    "required": []
                }),
            },
        },
        ToolDefinition {
            tool_type: "function".to_string(),
            function: FunctionDef {
                name: "complete_task".to_string(),
                description: "Mark the current task as completed. Call this IMMEDIATELY after you finish a task — whether it is an analysis task, a file operation, or a skill call. This is the ONLY valid way to record task completion; writing 'Task X completed' in text is NOT sufficient and will be ignored by the system.".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "task_id": {
                            "type": "integer",
                            "description": "The id of the task you just completed (must match the current task's id)"
                        },
                        "summary": {
                            "type": "string",
                            "description": "One-sentence summary of what was accomplished"
                        },
                        "completion_type": {
                            "type": "string",
                            "enum": ["success", "partial_success", "failure"],
                            "description": "Required completion classification. Use partial_success when only part of the requirement was fulfilled, and failure when the task goal was not achieved."
                        }
                    },
                    "required": ["task_id", "completion_type"]
                }),
            },
        },
        ToolDefinition {
            tool_type: "function".to_string(),
            function: FunctionDef {
                name: "update_task_plan".to_string(),
                description: "Revise the task plan when current tasks are unusable (e.g. chat_history returned irrelevant data for a city comparison). Call with the new task list. Use when: (1) a task's result is clearly not useful for the user's goal; (2) the plan was wrong (e.g. used chat_history for place comparison). Pass `tasks` array with id, description, tool_hint, completed.".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "tasks": {
                            "type": "array",
                            "description": "New task list. Each task: {id, description, tool_hint?, completed: false}",
                            "items": {
                                "type": "object",
                                "properties": {
                                    "id": {"type": "number"},
                                    "description": {"type": "string"},
                                    "tool_hint": {"type": "string"},
                                    "completed": {"type": "boolean", "default": false}
                                },
                                "required": ["id", "description"]
                            }
                        },
                        "reason": {
                            "type": "string",
                            "description": "Brief reason for the plan revision (e.g. chat_history had no relevant city data)"
                        }
                    },
                    "required": ["tasks"]
                }),
            },
        },
    ]
}

// ─── Helpers ────────────────────────────────────────────────────────────────

fn chat_data_root() -> PathBuf {
    skilllite_executor::chat_root()
}

fn normalize_date(date: &str) -> Result<String> {
    let trimmed = date.trim();
    let compact = if is_iso_date(trimmed) {
        // ASCII digits and '-' only, so these byte indexes are char boundaries.
        format!("{}{}{}", &trimmed[0..4], &trimmed[5..7], &trimmed[8..10])
    } else if is_compact_date(trimmed) {
        trimmed.to_string()
    } else {
        return Err(crate::Error::validation(format!(
            "Invalid date '{trimmed}'. Use YYYY-MM-DD or YYYYMMDD."
        )));
    };
    Ok(format!(
        "{}-{}-{}",
        &compact[0..4],
        &compact[4..6],
        &compact[6..8]
    ))
}

fn is_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
}

fn is_compact_date(value: &str) -> bool {
    value.len() == 8 && value.bytes().all(|byte| byte.is_ascii_digit())
}

fn require_session_key(raw: &str) -> Result<&str> {
    let key = raw.trim();
    if key.is_empty()
        || key.contains('/')
        || key.contains('\\')
        || key.contains('\0')
        || key.contains("..")
    {
        return Err(crate::Error::validation(format!(
            "Invalid session_key '{key}'. Use a single name without path separators."
        )));
    }
    Ok(key)
}

// ─── Execution ──────────────────────────────────────────────────────────────

pub(super) fn execute_chat_history(args: &Value) -> Result<String> {
    let session_key = require_session_key(
        args.get("session_key")
            .and_then(|v| v.as_str())
            .unwrap_or("default"),
    )?;
    let date = match args.get("date").and_then(|v| v.as_str()) {
        Some(raw) => Some(normalize_date(raw)?),
        None => None,
    };

    let chat_root = chat_data_root();
    let transcripts_dir = chat_root.join("transcripts");

    if !transcripts_dir.exists() {
        return Ok("No chat history found. Transcripts directory does not exist.".to_string());
    }

    let entries = if let Some(ref d) = date {
        let path = skilllite_executor::transcript::transcript_path_for_session(
            &transcripts_dir,
            session_key,
            Some(d),
        );
        if path.exists() {
            skilllite_executor::transcript::read_entries(&path)?
        } else {
            return Ok(format!(
                "No chat history found for session '{}' on date {}.",
                session_key, d
            ));
        }
    } else {
        skilllite_executor::transcript::read_entries_for_session(&transcripts_dir, session_key)?
    };

    if entries.is_empty() {
        return Ok(format!(
            "No chat history found for session '{}'.",
            session_key
        ));
    }

    use skilllite_executor::transcript::TranscriptEntry;
    let mut lines = Vec::new();
    for entry in entries {
        match entry {
            TranscriptEntry::Session { .. } => {}
            TranscriptEntry::Message {
                role,
                content,
                images,
                ..
            } => {
                let text = content.as_deref().unwrap_or("").trim();
                let img_note = match images {
                    Some(im) if !im.is_empty() => format!(" [{} image(s)]", im.len()),
                    _ => String::new(),
                };
                if !text.is_empty() || !img_note.is_empty() {
                    lines.push(format!("[{}] {}{}", role, text, img_note));
                }
            }
            TranscriptEntry::Compaction {
                summary: Some(s), ..
            } => {
                lines.push(format!("[compaction] {}", s));
            }
            TranscriptEntry::Compaction { .. } => {}
            _ => {}
        }
    }
    Ok(lines.join("\n\n"))
}

pub(super) fn execute_chat_plan(args: &Value) -> Result<String> {
    let session_key = require_session_key(
        args.get("session_key")
            .and_then(|v| v.as_str())
            .unwrap_or("default"),
    )?;
    let date = match args.get("date").and_then(|v| v.as_str()) {
        Some(raw) => Some(normalize_date(raw)?),
        None => None,
    };

    let chat_root = chat_data_root();
    let plans_dir = chat_root.join("plans");

    let plan =
        skilllite_executor::plan::read_latest_plan(&plans_dir, session_key, date.as_deref())?;

    let Some(plan) = plan else {
        let date_str = date.unwrap_or_else(|| chrono::Local::now().format("%Y-%m-%d").to_string());
        return Ok(format!(
            "No plan found for session '{}' on date {}.",
            session_key, date_str
        ));
    };

    let task = plan.get("task").and_then(|v| v.as_str()).unwrap_or("");
    let empty: Vec<Value> = vec![];
    let steps = plan
        .get("steps")
        .and_then(|v| v.as_array())
        .unwrap_or(&empty);

    let mut lines = vec![format!("Task: {}", task), "Steps:".to_string()];
    for (i, step) in steps.iter().enumerate() {
        let desc = step
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let status = step
            .get("status")
            .and_then(|v| v.as_str())
            .unwrap_or("pending");
        lines.push(format!("  {}. [{}] {}", i + 1, status, desc));
    }
    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::{execute_chat_history, execute_chat_plan};
    use serde_json::json;

    #[test]
    fn chat_history_rejects_cjk_month_day_without_panicking() {
        let err = execute_chat_history(&json!({"date": "1月2日"})).unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("YYYY-MM-DD"),
            "expected a date validation error, got {msg}"
        );
        assert!(msg.contains("1月2日"), "{msg}");
    }

    #[test]
    fn chat_plan_rejects_cjk_month_day_without_panicking() {
        let err = execute_chat_plan(&json!({"date": "1月2日"})).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("YYYY-MM-DD"), "{msg}");
        assert!(msg.contains("1月2日"), "{msg}");
    }

    #[test]
    fn chat_history_rejects_session_key_path_escape() {
        let err = execute_chat_history(&json!({
            "session_key": "../../../../../tmp/skilllite-outside-secret"
        }))
        .unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("Invalid session_key"),
            "expected session_key rejection, got {msg}"
        );
        assert!(!msg.contains("SECRET"), "{msg}");
    }

    #[test]
    fn chat_history_rejects_date_path_escape() {
        let err = execute_chat_history(&json!({"date": "../../../../outside"})).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("YYYY-MM-DD"), "{msg}");
    }

    #[test]
    fn chat_history_accepts_iso_compact_dates_and_unicode_session() {
        for date in ["2026-12-07", "20261207"] {
            let msg = execute_chat_history(&json!({"date": date, "session_key": "每日"}))
                .unwrap_or_else(|err| panic!("date {date} should be accepted, got {err}"));
            assert!(!msg.contains("SECRET"), "{msg}");
            assert!(!msg.contains("Invalid"), "{msg}");
        }
    }
}
