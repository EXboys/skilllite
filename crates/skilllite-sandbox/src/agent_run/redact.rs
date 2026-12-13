//! Redact subscription tokens before a line leaves the sandbox.

/// Replace each `sk-` token with `[redacted]`.
///
/// This covers Anthropic keys (`sk-ant-…`) and OpenAI keys (`sk-proj-…` and `sk-…`).
/// `sk-` must begin a token. An ASCII letter, digit, or `_` immediately before
/// the marker keeps that occurrence, so words such as `task-` and `ask-` stay intact.
///
/// The marker and the token body are ASCII. Surrounding text, including
/// non-ASCII characters, is copied through on character boundaries.
pub fn redact_line(line: &str) -> String {
    const MARKER: &str = "sk-";
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(index) = rest.find(MARKER) {
        if !token_starts_at(rest, index) {
            let end = index + MARKER.len();
            out.push_str(&rest[..end]);
            rest = &rest[end..];
            continue;
        }
        out.push_str(&rest[..index]);
        out.push_str("[redacted]");
        let after = &rest[index + MARKER.len()..];
        let skip = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            .map(char::len_utf8)
            .sum::<usize>();
        rest = &after[skip..];
    }
    out.push_str(rest);
    out
}

/// `sk-` starts a token at the beginning of `text` or after a non-identifier character.
fn token_starts_at(text: &str, index: usize) -> bool {
    if index == 0 {
        return true;
    }
    !text[..index]
        .chars()
        .next_back()
        .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_token_and_keeps_non_ascii_text() {
        let line = "你好 sk-ant-abc_123-XYZ 世界";
        assert_eq!(redact_line(line), "你好 [redacted] 世界");
    }

    #[test]
    fn leaves_unrelated_text_unchanged() {
        assert_eq!(redact_line("no token here"), "no token here");
    }

    #[test]
    fn redacts_openai_project_key_and_keeps_non_ascii() {
        assert_eq!(
            redact_line("密钥 sk-proj-abc_1 中文"),
            "密钥 [redacted] 中文"
        );
    }

    #[test]
    fn redacts_marker_with_empty_body() {
        assert_eq!(
            redact_line("prefix sk-ant- suffix"),
            "prefix [redacted] suffix"
        );
    }

    #[test]
    fn keeps_hyphenated_words_that_only_contain_the_marker() {
        assert_eq!(redact_line("task-123"), "task-123");
        assert_eq!(redact_line("ask-user"), "ask-user");
        assert_eq!(redact_line("disk-usage"), "disk-usage");
        assert_eq!(redact_line("flask-cors"), "flask-cors");
        assert_eq!(redact_line("mask-😀"), "mask-😀");
        assert_eq!(
            redact_line("更新 task-列表 和 ask-user"),
            "更新 task-列表 和 ask-user"
        );
    }

    #[test]
    fn redacts_a_delimited_key_after_a_hyphenated_word() {
        assert_eq!(
            redact_line("更新 task-123 密钥 sk-proj-abc_1 中文"),
            "更新 task-123 密钥 [redacted] 中文"
        );
        assert_eq!(
            redact_line(r#"{"path":"src/task-runner.py","key":"sk-ant-abc"}"#),
            r#"{"path":"src/task-runner.py","key":"[redacted]"}"#
        );
        assert_eq!(redact_line("😀sk-ant-abc ✅"), "😀[redacted] ✅");
    }
}
