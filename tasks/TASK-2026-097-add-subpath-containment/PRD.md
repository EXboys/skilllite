# PRD

## Background

`skilllite add` is the normal install path for GitHub skills. Zip extraction already rejects entries that leave the extraction root, but GitHub tree URLs and shorthand sources pass the trailing subpath straight into `repo_dir.join(subpath)`. That join can walk out of the clone or replace it with an absolute path, so install content is no longer limited to the fetched repository.

## Objective

Installing from a remote or shorthand source must only discover skills inside the cloned or extracted repository tree.

## Functional Requirements

- FR-1: A subpath with `..`, a root, or a Windows prefix is rejected with a validation error.
- FR-2: After canonicalization, the discovered skill path must stay under the canonical repository root.
- FR-3: In-repo relative subpaths such as `skills/legit` continue to install.

## Non-Functional Requirements

- Security: Fail closed. Do not copy or list skills from outside the source tree.
- Performance: One canonicalize per existing candidate path is acceptable.
- Compatibility: Existing documented sources (`owner/repo`, `owner/repo@skill-name`, local paths, ZIP packages) keep working.

## Constraints

- Technical: Keep the change inside skill-add discovery and its two callers.
- Timeline: Single bug-fix PR.

## Success Metrics

- Metric: Crafted `../` and absolute subpath installs
- Baseline: Outside skill is copied into the project skills directory
- Target: Command fails and the outside skill is not installed

## Rollout

- Rollout plan: Ship in the next CLI release.
- Rollback plan: Revert the discovery containment check.
