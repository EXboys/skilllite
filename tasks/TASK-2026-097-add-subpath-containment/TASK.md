# TASK Card

## Metadata

- Task ID: `TASK-2026-097`
- Title: Keep skilllite add subpaths inside the cloned repo
- Status: `in_review`
- Priority: `P0`
- Owner: `agent`
- Contributors:
- Created: `2026-12-30`
- Target milestone:

## Problem

`skilllite add` accepts GitHub tree URLs and `owner/repo/subpath` shorthand, then joins that subpath onto the clone directory with no containment check. A source such as `https://github.com/example/repo/tree/main/../outside-skill` installs a local skill that lives beside the clone temp directory. An absolute subpath such as `/tmp/.../outside-skill` ignores the clone root entirely because `Path::join` replaces the base when the second path is absolute.

## Scope

- In scope:
  - Reject `skilllite add` / repair discovery subpaths that are absolute, contain `..`, or canonicalize outside the cloned/extracted repo.
  - Keep legitimate in-repo subpaths working.
  - Add regression tests and EN/ZH notes for the rejected sources.
- Out of scope:
  - Skill directory-name containment already covered by open PR #184.
  - Copy-time symlink following already covered by open PR #188.
  - MCP `skill_name` join escape already covered by open PRs #125/#184.

## Acceptance Criteria

- [x] `discover_skills` refuses `..` and absolute subpaths instead of returning a directory outside the repo.
- [x] A symlink under the repo that resolves outside the repo is refused.
- [x] `skilllite add .../tree/main/skills/legit` still installs an in-repo skill.
- [x] Regression tests fail if the containment check is removed.
- [x] EN and ZH docs mention that add subpaths must stay inside the source repository.

## Risks

- Risk: Over-rejecting valid nested subpaths such as `skills/foo`.
  - Impact: Legitimate GitHub tree installs fail.
  - Mitigation: Allow normal relative components; only reject parent, root, prefix, and canonical escapes.

## Validation Plan

- Required tests:
  - Unit tests in `crates/skilllite-commands/src/skill/add/discovery.rs`
- Commands to run:
  - `cargo test -p skilllite-commands --lib skill::add::discovery`
  - `cargo test -p skilllite-commands --lib`
  - `cargo fmt --all -- --check`
  - `cargo clippy -p skilllite-commands --all-targets -- -D warnings`
  - `python3 scripts/validate_tasks.py`
- Manual checks:
  - Reproduce the pre-fix CLI install of an outside skill from a crafted tree URL.

## Regression Scope

- Areas likely affected:
  - `skilllite add`
  - `update_skill_from_source` repair path
- Explicit non-goals:
  - Changing clone, zip extraction, or admission scanning.

## Links

- Source TODO section: daily critical bug sweep
- Related PRs/issues: #184, #188
- Related docs: `README.md`, `docs/zh/README.md`, `docs/en/GETTING_STARTED.md`, `docs/zh/GETTING_STARTED.md`

## Validation Evidence

- Pre-fix CLI: `skilllite add https://github.com/example/repo/tree/main/../outside-skill --force --scan-offline` installed `stolen-skill` and copied `SECRET_MARKER_OUTSIDE_ADD`.
- Pre-fix CLI: absolute subpath `/tmp/add-escape-repro/tmp/outside-skill` was listed by `--list`.
- After fix, both sources fail with `Skill subpath escapes the source repository`.
- After fix, `.../tree/main/skills/legit` still installs `legit`.
- `cargo test -p skilllite-commands --lib skill::add::discovery`: 4 passed.
- With containment checks disabled, the parent, absolute, and symlink tests failed (`exit 101`) because discovery returned the outside path.
- `cargo test -p skilllite-commands --lib`: 27 passed.
- `cargo test --workspace`: exit 0 after linking the CLI binary.
- `cargo test -p skilllite`: exit 0.
- `cargo fmt --all -- --check`: exit 0.
- `python3 scripts/validate_tasks.py`: `Task validation passed (76 task directories checked).`
- `cargo clippy --all-targets -- -D warnings` still fails on pre-existing `skilllite-agent` lints (`needless_bool` in helpers.rs, `items_after_test_module` in registry.rs and types/feedback.rs). `cargo clippy -p skilllite-commands --all-targets -- -D warnings` also hits pre-existing `dead_code` on `PlanAction::ReindexMemory`. Neither file was changed.
