# PRD

## Background

Installing a skill copies its directory onto the host, before any sandbox runs. On 2026-11-30, `origin/main` was still `f07126c`. `copy_dir_filtered` follows symlinks. A repository or local skill directory can therefore place host file bytes into the skills root during `skilllite add`.

## Objective

Fail closed when a skill symlink points outside the skill directory, and still install ordinary files that stay inside that directory.

## Functional Requirements

- FR-1: `copy_skill` must reject a symlink file whose canonical target is outside the source skill directory, leave the outside bytes unchanged, and leave an existing destination in place.
- FR-2: `copy_skill` must reject a symlink directory whose canonical target is outside the source skill directory and must not create that tree under the destination.
- FR-3: A regular file such as `scripts/报告.py` must still copy with its original bytes.
- FR-4: A symlink whose canonical target stays inside the source skill directory must still contribute those bytes, and a directory symlink cycle must terminate.

## Non-Functional Requirements

- Security: Default install behavior becomes stricter. No new network permission and no sandbox-level change.
- Performance: One walk of the skill tree before the destination is replaced, plus the existing copy walk.
- Compatibility: Skills made of regular files install as before. Excluded directories such as `.git` and `node_modules` stay excluded.

## Constraints

- Technical: Task id `086` avoids unmerged task numbers `075`–`085`. Do not join this change into open PR #132 or #184.
- Timeline: Single bugfix.

## Success Metrics

- Metric: Regression tests fail before the check and pass after it.
- Baseline: `copy_skill` returns `Ok` and the destination file contains `保留 中文` copied from outside the skill directory.
- Target: The same call returns an error containing `symlink`, the outside file still contains `保留 中文`, and the previous destination is unchanged.

## Rollout

- Rollout plan: Ship with skill install and OpenClaw skill import, which both call `copy_skill`.
- Rollback plan: Revert the symlink walk in `discovery.rs`.
