---
okf_version: "0.2"
---

# UniManagementSystem project wiki

> **This wiki is not evidence.** It is an agent-written map of things that live elsewhere: the Java sources in `src/`, the ports in `rust/` and `rattle/`, the recorded cases in `rust/app-cases/` and the ports' own docs ([Rattle README](../../../rattle/README.md); for the Rust [RULES](../../../rust/RULES.md), [DECISIONS](../../../rust/DECISIONS.md), [MAP](../../../rust/MAP.md), [GLOSSARY](../../../rust/GLOSSARY.md)). When a page disagrees with them, they win and the page gets fixed. Behaviour is settled by running the Java program, never by quoting this wiki.

Format: Google's Open Knowledge Format (OKF) v0.2. Every page has YAML frontmatter with `type`, `sources`, `generated`, `verified` and `status`. All pages are `status: draft` with `verified: []` until a human checks them.

## What this repo is

A university management console program written in Java (NetBeans project, entry point `tester.Tester`) by four students, and two ports of it. The Rust port under `rust/` reproduces it byte for byte, and `rust/tui/` is a full-screen interface over that port. The Rattle port under `rattle/` follows the Rust file by file, in Anthropic's Rust-like language, and is proved to have no undefined behavior, which says nothing about its output. The Java is the reference; both ports are checked against recordings of it. Bugs are fixed in all three together.

## Pages

| Page | Type | Read it to learn |
|---|---|---|
| [code-map.md](code-map.md) | map | Where the Java, the Rust and the Rattle live, how they map to each other, and what not to edit. |
| [subsystems.md](subsystems.md) | register | The four subsystems: their menus, the data they share, the cases that cover them and the bugs that were fixed. |
| [port-status.md](port-status.md) | status | What is ported and checked, the last test and lint results, known gaps, and how to refresh. Has `stale_after`. |
| [log.md](log.md) | log | Changes to this wiki, newest first. |

## Working rules

Standing rules, from [AGENTS.md](../../../AGENTS.md) and [rust/RULES.md](../../../rust/RULES.md). Those files win if they differ.

1. `src/` is the oracle the ports are checked against. Edit it only to fix a bug or make a change the user asked for, with both ports in step.
2. Never hand-edit a recording (`rust/app-cases/*.out`, `.exit`, `.today`) or `rust/app/src/java/number_oracle.tsv`. Regenerate them from Java.
3. When a port and the Java disagree, fix the port, unless the Java has the bug. Then fix all three, re-record and add it to [DECISIONS D-13](../../../rust/DECISIONS.md).
4. A behaviour change goes to all three programs, with a recorded case, in the same change.
5. Before committing Rust: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` all pass, in `rust/app` and in `rust/tui`.
6. Before committing Rattle: build it, replay the cases and run the oracle, as [rattle/README.md](../../../rattle/README.md) says. Keep each `.rt` file close to its `.rs` twin.
7. Keep answers short and plain.

## Agent rules for this wiki

1. Sources beat the wiki. Open the linked file before acting on a row.
2. Link, don't copy. Don't paste recorded output or source code into pages; name the case or the function.
3. After adding a case, a decision or a fix to a port: update [port-status.md](port-status.md) (and [subsystems.md](subsystems.md) if a subsystem's coverage or bug list changed) and add a line to [log.md](log.md) in the same change.
4. After `stale_after` on [port-status.md](port-status.md) has passed, rerun its checks and refresh it before relying on its numbers.
5. Cite commands and commits as quoted `resource` strings. Every page keeps `sources`.
6. Update `generated` when you rewrite a page. Add to `verified` only when a human has checked it.

## Lint

Run from `docs/agent/wiki/` in a POSIX shell. These read markdown only.

```bash
# 1. Every relative link resolves
for f in *.md; do sed '/^```/,/^```/d' "$f" | grep -o '](\([^)#]*\)' | sed 's/^](//' | grep -v '^https\?:' | while read -r p; do [ -n "$p" ] && [ ! -e "$p" ] && echo "$f: missing $p"; done; done
```

```bash
# 2. Every unquoted frontmatter resource path exists
for f in *.md; do sed -n '/^---$/,/^---$/p' "$f" | grep -o 'resource: [^"].*' | sed 's/resource: //' | while read -r p; do [ ! -e "$p" ] && echo "$f: missing resource $p"; done; done
```

```bash
# 3. Every page except index.md has type and sources
for f in *.md; do [ "$f" = index.md ] && continue; head -40 "$f" | grep -q '^type:' || echo "$f: no type"; head -40 "$f" | grep -q '^sources:' || echo "$f: no sources"; done
```

No output means clean.
