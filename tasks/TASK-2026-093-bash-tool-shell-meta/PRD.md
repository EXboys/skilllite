# PRD

## Background

Bash-tool skills declare an allowed command prefix and then execute the model-supplied string with `sh -c`. The validator treated `&&` as dangerous and ignored a bare `&`. The shell still splits on that `&`.

## Objective

A bash-tool command that contains an unquoted `&`, `<`, or `>` is rejected before `sh -c`. A quoted URL query string remains valid.

## Functional Requirements

- FR-1: Reject unquoted `&`, `<`, and `>` after NFKC normalization.
- FR-2: Accept those characters inside single or double quotes.
- FR-3: Reject an unclosed quote.
- FR-4: Treat a backslash outside quotes as escaping the next character.

## Non-Functional Requirements

- Security: Default behavior becomes stricter. No new allow path.
- Performance: One linear scan of the command string.
- Compatibility: Commands that do not use unquoted shell metacharacters are unchanged. `&&`, `;`, and `|` stay rejected.

## Constraints

- Technical: Keep the check inside `skilllite-sandbox` so both the agent and the CLI share it.
- Timeline: Minimal fix only.

## Success Metrics

- Metric: The injected second command is rejected by `validate_bash_command`.
- Baseline: `sh -c 'agent-browser open https://example.com?q=1&echo INJECTED'` runs `echo`.
- Target: The same string returns `UnquotedMeta('&')`.

## Rollout

- Rollout plan: Ship with the validator change and EN/ZH architecture note.
- Rollback plan: Revert the validator commit.
