---
type: log
title: Wiki change log
description: Changes to this wiki, newest first.
sources:
  - resource: index.md
generated:
  by: "claude-code"
  at: "2026-12-15T17:00:00+00:00"
verified: []
status: draft
---

# Wiki change log

## 2026-12-15

- Created the wiki: [index.md](index.md), [code-map.md](code-map.md), [subsystems.md](subsystems.md), [port-status.md](port-status.md) and this log, after the Rust port landed in `rust/` (commit `a33a8d6`) and its docs (README, RULES, DECISIONS, MAP, GLOSSARY) were written.
- Added cases `srms_fee_filter_min` and `pcs_material_counts`, recorded from Java, for the two kept bugs no case reached; updated [subsystems.md](subsystems.md).
- Recorded the first check results in [port-status.md](port-status.md): fmt and clippy clean, 15 unit tests pass, 32 of 32 cases match, and re-recording and oracle regeneration are byte-identical.
