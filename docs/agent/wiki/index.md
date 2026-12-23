---
okf_version: "0.2"
---

# UniManagementSystem project wiki

> **This wiki is not evidence.** It points at things that live elsewhere. When a page disagrees with the source or with a run of the Java program, they win and the page gets fixed.

A university management console program in Java, and two ports of it that must behave exactly the same. The Rust port has a full-screen interface over it. The Rattle port is proved to have no undefined behavior, which says nothing about its output.

| Page | What it tells |
|---|---|
| [code-map.md](code-map.md) | Where things are, and which Java class is where in the ports |
| [subsystems.md](subsystems.md) | The four subsystems, their recorded cases, and the program's own words |
| [port-status.md](port-status.md) | What the last checks gave |
| [log.md](log.md) | Changes to the wiki |

The rules for changing the code are in [AGENTS.md](../../../AGENTS.md), and the reasons behind it in [DECISIONS](../../../rust/DECISIONS.md).

## Rules for this wiki

1. Link, don't copy. Name the case or the function instead of pasting output or code.
2. The format is Google's Open Knowledge Format (OKF) 0.2. Every page starts with `type`, `title`, `sources`, `generated`, `verified` and `status`. Change `generated` when you rewrite a page. `status` is `draft` and `verified` empty until a human has checked the page. A source is a path, or a command in quotes.
3. After `stale_after` in [port-status.md](port-status.md), run its checks again before relying on it.

## Lint

`python3 tools/check.py docs` checks all links, and runs this in this folder. No output means clean.

```bash
# Each file under sources is there
grep -H '^  - resource: [^"]' *.md | while IFS=' ' read -r f _ _ p; do [ -e "$p" ] || echo "$f no $p"; done
```

```bash
# Every page but this one has a type and sources
for f in [!i]*.md; do for key in type sources; do grep -q "^$key:" "$f" || echo "$f: no $key"; done; done
```
