# Full-screen interface

The University Management System with arrow keys instead of typed numbers. It is the [Rust port](../README.md) with another screen in front: the menus, rules and results are the same.

![Adding a registrant: the answers so far, and a list of programmes to pick from](../../docs/images/tui-form.png)

## Run it

Needs Rust 1.88 or later and a terminal of at least 44 by 12 characters. From 120 wide, menus and results sit side by side.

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
| Tab | Show the text on the full screen, and back |
| Ctrl+C | Quit, after asking |

Where the program wants an ID, start typing a name or a part of the ID, and pick from the list. If the program has just listed what it will take, the list starts with only that. Where you change something, the old value is filled in.

Your changes are saved each time a menu is shown, in `ums-data.txt` in the folder you start it from ([more](../../README.md#your-data)). The quit window says what would be lost.

Some forms can't be left halfway, as in the console program: finish them and answer No at the end.

## How it works

The port can run with a `FrontEnd` in place of the console ([DECISIONS D-16](../DECISIONS.md)). It tells the front end what it shows, and for each line it would read, what kind of question that is, what it takes and what the old value was.

| File | What |
|---|---|
| `src/page.rs` | What the program has shown since the last screen. |
| `src/control.rs` | The control for each kind of question: a list, buttons, or a field with suggestions. |
| `src/field.rs` | The text field. |
| `src/app.rs` | What is on screen, and what each key does. Knows nothing of the terminal. |
| `src/view.rs` | Draws it. |
| `src/main.rs` | The terminal, and the `FrontEnd`. |
| `src/replay.rs` | The tests below. |

## Test it

```bash
cd rust/tui && cargo test
```

- **Recorded sessions.** Every session in [`../app-cases`](../app-cases) is played with key presses, and the program must print what the Java printed, byte for byte. Of the 2,359 lines, 2,338 can be given with keys. The rest are mistakes that the interface doesn't let you make, such as `x` in a menu, and go to the program directly.
- **Random keys.** 40 sessions of 150 answers each must not crash or get stuck. `UMS_TUI_SEED=1000 cargo test random` tries others.

Both draw each screen at sizes from 20 by 5 to 150 by 45. A third test checks what 16 of the questions offer.
