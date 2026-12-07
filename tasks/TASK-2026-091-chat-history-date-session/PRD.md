# PRD

## Background

`chat_history` and `chat_plan` are default agent tools. The model chooses `date` and `session_key`. The date helper sliced an 8-byte string, and the session key was joined into the transcript path.

## Objective

A call either reads the named session inside the chat transcripts or plans directory, or returns a validation error. It does not panic on a Chinese date and does not read a `.jsonl` file outside the transcripts directory.

## Functional Requirements

- FR-1: Accept only `YYYY-MM-DD` and `YYYYMMDD` after trimming. Reject every other date, including `1月2日` and any date containing `..`.
- FR-2: Reject an empty session key and a session key containing `/`, `\`, NUL, or `..`.
- FR-3: Keep omitted `session_key` as `default`.
- FR-4: Keep Unicode session keys that are a single path component, including `每日`.

## Non-Functional Requirements

- Security: validation happens before any transcript or plan path is built.
- Performance: the checks scan one short string.
- Compatibility: dates and session keys that already matched the tool description still work.

## Constraints

- Technical: stay inside `skilllite-agent` chat data tools. Do not change the executor filename matcher.
- Timeline: one patch.

## Success Metrics

- Metric: the panic test and the outside-file test fail on the old helper and pass after validation.
- Baseline: before the fix, date `1月2日` panicked with `end byte index 6 is not a char boundary; it is inside '日'`, and the traversal session key returned `Ok("[user] SECRET")`.

## Rollout

Ship with the agent crate. No flag.
