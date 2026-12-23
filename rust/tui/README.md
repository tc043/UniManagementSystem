# Full-screen interface

The University Management System with arrow keys instead of typed numbers. It is the [Rust port](../README.md) with another screen in front: the menus, rules and results are the same.

![Adding a registrant: the answers so far, and a list of programmes to pick from](../../docs/images/tui-form.png)

## Run it

Needs Rust 1.88 or later and a terminal of at least 44 by 12 characters. From 133 wide, menus and results sit side by side.

```bash
cd rust/tui && cargo run --release
```

| Key | Does |
|---|---|
| ↑ ↓ | Move in a menu or a list |
| ← → | Move between buttons |
| Enter | Choose |
| 1 to 9 | Choose from a menu at once. Most buttons take their first letter. |
| Esc | Go back, or clear what is typed |
| PgUp PgDn | Scroll the text |
| Home End | To the start or end of the text, or of a list to pick from. In what you type, they move the cursor. |
| Tab | Show the text on the full screen, and back |
| Ctrl+C | Quit, after asking |

Where the program wants an ID, start typing a name or a part of the ID, and pick from the list. Where you change something, the old value is filled in.

Your changes are [saved](../../README.md#your-data) each time a menu is shown. The quit window says what would be lost.

Some forms can't be left halfway, as in the console program: finish them and answer No at the end.

## How it works

The port runs with a `FrontEnd` in place of the console. For each line it would read, it says what kind of question that is, what it takes and what the old value was ([DECISIONS D-16](../DECISIONS.md#d-16-the-full-screen-interface-stands-in-for-the-console)).

In `src/`, `control.rs` turns a question into a list, buttons or a field, `app.rs` says what each key does, `view.rs` draws, and `main.rs` has the terminal and the `FrontEnd`.

## Test it

```bash
cd rust/tui && cargo test
```

- **Recorded sessions.** Every session in [`../app-cases`](../app-cases) is played with key presses, and the program must print what the Java printed. At least 98% of the lines must come from keys. The rest, such as `x` in a menu, go to the program directly.
- **Random keys.** 40 sessions of up to 150 answers must not crash or get stuck. `UMS_TUI_SEED=1000 cargo test random` tries others.
- **What is offered.** For 24 questions, exactly the choices that the program takes.

All of them draw to a test screen, not to a real terminal.
