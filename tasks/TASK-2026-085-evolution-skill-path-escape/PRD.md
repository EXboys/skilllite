# PRD

## Background

Evolution persists a model-written skill under `_evolved/_pending` until a person confirms it. The directory name and the script path both come from the model JSON. On 2026-11-29, `origin/main` was still `f07126c`. Joining those strings created files outside the pending directory.

## Objective

Fail closed when a generated skill name or entry script would leave `_pending`, without blocking an ordinary `scripts/` entry or a Unicode skill name.

## Functional Requirements

- FR-1: A skill name must be one normal path segment. `.`, `..`, a separator, and an absolute path are rejected before any filesystem change.
- FR-2: `entry_point` must be relative and made only of normal components, so `scripts/main.py` and `scripts/报告.py` stay under the skill directory.
- FR-3: An existing skill directory that is a symlink, or whose canonical path is outside `_pending`, is rejected.
- FR-4: A rejected path returns no generated skill and does not create the outside file.
- FR-5: Content and document checks still run only after the path is accepted.

## Non-Functional Requirements

- Security: Default behavior becomes stricter. No new approval bypass and no new network permission.
- Performance: Path checks are lexical, plus at most two `canonicalize` calls when the skill directory already exists.
- Compatibility: Confirmed skills and the confirm/reject commands are unchanged. A normal pending skill name still writes.

## Constraints

- Technical: Do not reopen open PRs #132, #185, or #186. Task id `085` avoids unmerged task numbers `075`–`084`.
- Timeline: Single bugfix.

## Success Metrics

- Metric: Regression tests fail before the check and pass after it.
- Baseline: A name `x/../../../../pwned` passed the lexical prefix check and wrote `SKILL.md` outside the skills root. An absolute entry wrote `/tmp/skilllite-pwn.py`.
- Target: The same inputs produce no outside file.

## Rollout

- Rollout plan: Ship with skill synthesis. No env or command change.
- Rollback plan: Revert the path resolver in `generate.rs`.
