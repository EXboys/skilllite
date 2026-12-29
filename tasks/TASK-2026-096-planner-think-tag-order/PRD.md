# PRD

## Background

Task planning is on by default. The planner asks the model for a JSON task array and first strips `<think>…</think>` reasoning blocks. The current strip loop looks up `</think>` from the start of the string. If a closer appears before the opener, the loop rewrites the string into a longer copy of itself and never terminates.

## Objective

Planner parsing must finish for reversed or leftover think tags, while still stripping a normal paired reasoning block before JSON parse.

## Functional Requirements

- FR-1: Match `</think>` only after the `<think>` currently being stripped.
- FR-2: If `<think>` has no later closer, drop from that opener to the end, matching current unclosed-block behavior.
- FR-3: A normal paired block before a JSON array still yields the parsed tasks.

## Non-Functional Requirements

- Security: No new trust boundary. The input remains untrusted model text.
- Performance: Stripping stays linear in the number of paired blocks and must not allocate a growing copy of the response.
- Compatibility: Valid planner JSON and normal think-tag wrapping keep the same parse result.

## Constraints

- Technical: Minimal change in `parse_task_list`. No new crate dependencies.
- Timeline: Single bug-fix PR.

## Success Metrics

- Metric: Reversed-tag parse returns.
- Baseline: Current loop grows the string on each iteration.
- Target: Regression test completes and either parses remaining JSON or returns the existing parse error.

## Rollout

- Rollout plan: Ship with the next agent crate build.
- Rollback plan: Revert the planner strip change.
