# PRD

## Background

The human evolution status report previews the latest log reasons. Failure events store raw model output, which is often non-ASCII. Byte slicing that preview panics and hides the rest of the report.

## Objective

`skilllite evolution status` prints a short reason preview for every recent event, including Chinese and emoji text, without aborting the process.

## Functional Requirements

- FR-1: Reasons longer than 50 bytes are previewed with a `...` suffix.
- FR-2: The preview is cut on a UTF-8 character boundary.
- FR-3: Reasons of 50 bytes or fewer are printed in full.

## Non-Functional Requirements

- Security: no change to auth, sandbox, or log contents.
- Performance: the clip is a few bytes of scanning per displayed event.
- Compatibility: `--json` output is unchanged. ASCII previews stay 47 bytes plus `...`.

## Constraints

- Technical: stay inside `skilllite-commands`; do not change the evolution log schema.
- Timeline: N/A

## Success Metrics

- Metric: the regression test with a CJK reason that straddles byte 47 passes.
- Baseline: the same string panics on `&reason[..47]`.

## Out of Scope

- Rewriting other status columns.
- Changing how failure reasons are recorded.
