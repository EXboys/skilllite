# Review Report

## Scope Reviewed

- Files/modules:
  - `crates/skilllite-commands/src/skill/add/discovery.rs`
  - `crates/skilllite-commands/src/skill/add/mod.rs`
  - `README.md`, `docs/zh/README.md`, `docs/en/GETTING_STARTED.md`, `docs/zh/GETTING_STARTED.md`
- Commits/changes: containment check for add/repair discovery subpaths

## Findings

- Critical: none remaining in this change
- Major: none
- Minor: workspace clippy still fails on pre-existing agent and commands lints unrelated to this fix

## Quality Gates

- Architecture boundary checks: `pass`
- Security invariants: `pass`
- Required tests executed: `pass`
- Docs sync (EN/ZH): `pass`

## Test Evidence

- Commands run:
  - Pre-fix CLI reproduction of `../outside-skill` and absolute subpath install/list
  - Post-fix CLI reproduction of the same sources plus `skills/legit`
  - `cargo test -p skilllite-commands --lib skill::add::discovery`
  - Falsification run with containment checks disabled
  - `cargo test -p skilllite-commands --lib`
  - `cargo test --workspace`
  - `cargo test -p skilllite`
  - `cargo fmt --all -- --check`
  - `python3 scripts/validate_tasks.py`
- Key outputs:
  - Pre-fix install copied `SECRET_MARKER_OUTSIDE_ADD`
  - Post-fix: `Skill subpath escapes the source repository: ../outside-skill`
  - Discovery tests: 4 passed; 3 failed when checks were disabled
  - Workspace tests: exit 0

## Decision

- Merge readiness: `ready`
- Follow-up actions: none for this containment bug
