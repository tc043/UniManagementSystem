//! Plays every recorded session of the Java program (`rust/app-cases`)
//! through the interface, with key presses, and checks that the program
//! printed what the Java did. Every screen is drawn at several sizes.
//!
//! A line that no key press can give, such as a letter where there is a menu,
//! goes to the program directly. [`KEYED`] says how many must not need that.
//!
//! A second test presses random keys, to find a crash or a dead end.

use crate::app::{App, Step};
use crate::control::{Control, Pick};
use crate::view;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::Terminal;
use std::ffi::OsStr;
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use ums::{FrontEnd, Records};

/// The least percentage of recorded lines that key presses must give.
const KEYED: usize = 95;
const SIZES: [(u16, u16); 5] = [(80, 24), (150, 45), (44, 12), (100, 30), (20, 5)];
/// How many random sessions to play, and how many answers each may give.
const RANDOM_SESSIONS: u64 = 40;
const RANDOM_ANSWERS: usize = 150;
/// Tells the test's own process which case to play, or which random session,
/// and where to write.
const CASE: &str = "UMS_TUI_CASE";
const SEED: &str = "UMS_TUI_SEED";
const RESULT: &str = "UMS_TUI_RESULT";

/// Where the key presses come from.
enum Keys {
    Recorded(std::vec::IntoIter<String>),
    Random(Random),
}

/// Keys at random, the same ones for the same seed.
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        // SplitMix64.
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        usize::try_from((z ^ (z >> 31)) % n as u64).unwrap()
    }

    fn event(&mut self) -> Event {
        const TYPED: [char; 16] = [
            'a', 'B', 's', 'y', 'N', 'r', '0', '1', '2', '3', '5', '9', ' ', '@', '.', 'é',
        ];
        const PASTED: [&str; 8] = [
            "ALICE TAN",
            "a@b.com",
            "XYZ",
            "ABCD1234",
            "3.5",
            "20",
            "👩‍🎓 学生\n\t\u{1b}[0m",
            "A name that is much too long for any of the columns it is going to be put in",
        ];
        const OTHER: [KeyCode; 14] = [
            KeyCode::Up,
            KeyCode::Down,
            KeyCode::Down,
            KeyCode::Left,
            KeyCode::Right,
            KeyCode::PageUp,
            KeyCode::PageDown,
            KeyCode::Home,
            KeyCode::End,
            KeyCode::Tab,
            KeyCode::BackTab,
            KeyCode::Backspace,
            KeyCode::Delete,
            KeyCode::Esc,
        ];
        let code = match self.below(10) {
            0..=2 => KeyCode::Enter,
            3..=5 => KeyCode::Char(TYPED[self.below(TYPED.len())]),
            6 => return Event::Paste(PASTED[self.below(PASTED.len())].to_string()),
            _ => OTHER[self.below(OTHER.len())],
        };
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }
}

struct Player {
    app: App,
    terminals: Vec<Terminal<TestBackend>>,
    keys: Keys,
    printed: String,
    result: PathBuf,
    keyed: usize,
    direct: usize,
}

impl Player {
    fn draw(&mut self) {
        for terminal in &mut self.terminals {
            terminal
                .draw(|frame| view::draw(frame, &mut self.app))
                .unwrap();
        }
    }

    fn press(&mut self, code: KeyCode) -> Step {
        let step = self
            .app
            .event(&Event::Key(KeyEvent::new(code, KeyModifiers::NONE)));
        self.draw();
        step
    }

    /// Presses random keys until one gives an answer.
    fn play_random(&mut self) -> Option<String> {
        if self.keyed == RANDOM_ANSWERS {
            return None;
        }
        self.keyed += 1;
        for _ in 0..10_000 {
            let Keys::Random(random) = &mut self.keys else {
                return None;
            };
            let event = random.event();
            let size = random.below(self.terminals.len());
            let step = self.app.event(&event);
            self.terminals[size]
                .draw(|frame| view::draw(frame, &mut self.app))
                .unwrap();
            match step {
                Step::Answer(line) => {
                    assert!(!line.contains(['\n', '\r']), "{line:?} is not one line");
                    return Some(line);
                }
                // Stays, as Esc does.
                Step::Quit => self.app.quitting = false,
                Step::Stay => {}
            }
        }
        panic!("no key gives an answer to {:?}", self.app.question);
    }

    /// Gives `line` with key presses, if the control can.
    fn answer(&mut self, line: &str) -> Option<String> {
        let (at, target) = match &self.app.control {
            Control::List(pick) | Control::Buttons(pick) => (pick.at, item_for(pick, line)?),
            Control::Entry(_) => {
                self.app
                    .event(&Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)));
                for c in line.chars() {
                    self.press(KeyCode::Char(c));
                }
                let Control::Entry(entry) = &self.app.control else {
                    return None;
                };
                let given = match entry.matches().first() {
                    Some(s) => s.answer.clone(),
                    None => entry.field.text(),
                };
                if !same(&given, line) {
                    return None;
                }
                return match self.press(KeyCode::Enter) {
                    Step::Answer(line) => Some(line),
                    _ => None,
                };
            }
        };
        let (forward, back) = match self.app.control {
            Control::List(_) => (KeyCode::Down, KeyCode::Up),
            _ => (KeyCode::Right, KeyCode::Left),
        };
        for _ in at..target {
            self.press(forward);
        }
        for _ in target..at {
            self.press(back);
        }
        match self.press(KeyCode::Enter) {
            Step::Answer(line) => Some(line),
            _ => None,
        }
    }
}

/// Whether the program takes both lines for the same answer.
fn same(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

/// The item that stands for `line`. Anything but a yes is a no, as it is for
/// the program.
fn item_for(pick: &Pick, line: &str) -> Option<usize> {
    let exact = pick.items.iter().position(|i| same(&i.answer, line));
    let (first, back) = (pick.items.first()?, pick.back);
    exact.or_else(|| back.filter(|_| ["Y", "yes", "R"].contains(&first.answer.as_str())))
}

impl FrontEnd for Player {
    fn start(&mut self, records: Records) {
        self.app.records = Some(records);
    }

    fn print(&mut self, text: &str) {
        self.printed.push_str(text);
        self.app.print(text);
    }

    fn read_line(&mut self) -> Option<String> {
        self.app.ask();
        self.draw();
        if matches!(self.keys, Keys::Random(_)) {
            return self.play_random();
        }
        // The keys that only look around must not change anything.
        for code in [
            KeyCode::PageDown,
            KeyCode::Tab,
            KeyCode::End,
            KeyCode::Right,
        ] {
            if self.app.zoomed || !matches!(code, KeyCode::End | KeyCode::Right) {
                assert_eq!(self.press(code), Step::Stay);
            }
        }
        if self.app.zoomed {
            assert_eq!(self.press(KeyCode::Tab), Step::Stay);
        }
        let Keys::Recorded(lines) = &mut self.keys else {
            return None;
        };
        let line = lines.next()?;
        Some(if let Some(given) = self.answer(&line) {
            self.keyed += 1;
            given
        } else {
            self.direct += 1;
            line
        })
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let result = format!("{} {}\n{}", self.keyed, self.direct, self.printed);
        std::fs::write(&self.result, result).unwrap();
    }
}

/// Plays one session. The end of the input ends the process, so each session
/// has a process of its own.
#[test]
#[ignore = "run by the other tests"]
fn play_one() {
    let keys = if let Ok(case) = std::env::var(CASE) {
        let input = std::fs::read(case).unwrap();
        let input = String::from_utf8_lossy(&input).into_owned();
        let lines: Vec<String> = input.lines().map(str::to_string).collect();
        Keys::Recorded(lines.into_iter())
    } else if let Ok(seed) = std::env::var(SEED) {
        Keys::Random(Random(seed.parse().unwrap()))
    } else {
        return;
    };
    ums::run_with(Box::new(Player {
        app: App::new(),
        terminals: SIZES
            .map(|(w, h)| Terminal::new(TestBackend::new(w, h)).unwrap())
            .into(),
        keys,
        printed: String::new(),
        result: std::env::var_os(RESULT).unwrap().into(),
        keyed: 0,
        direct: 0,
    }));
}

/// Runs `play_one` in a process of its own, and returns what it wrote.
fn run(variable: &str, value: &OsStr, today: &str, result: &Path) -> Result<String, String> {
    let process = Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "replay::play_one"])
        .env(variable, value)
        .env(RESULT, result)
        .env("UMS_TODAY", today)
        .output()
        .unwrap();
    if !process.status.success() {
        let out = String::from_utf8_lossy(&process.stdout).into_owned();
        return Err(out + &String::from_utf8_lossy(&process.stderr));
    }
    Ok(std::fs::read_to_string(result).unwrap())
}

fn play(input: &Path, result: &Path) -> Result<(usize, usize), String> {
    let read = |ext: &str| std::fs::read_to_string(input.with_extension(ext)).unwrap();
    let played = run(CASE, input.as_os_str(), read("today").trim(), result)?;
    let (counts, printed) = played.split_once('\n').unwrap();
    let expected = read("out");
    if printed != expected {
        let mut lines = expected.lines().zip(printed.lines()).enumerate();
        let first = lines.find(|(_, (e, p))| e != p);
        return Err(format!("the output differs, first at {first:?}"));
    }
    let (keyed, direct) = counts.split_once(' ').unwrap();
    Ok((keyed.parse().unwrap(), direct.parse().unwrap()))
}

/// Plays each of `sessions`, as many at a time as there are processors, with
/// a file for each to write its result to.
fn play_all<S: Sync, T: Send>(sessions: &[S], play: impl Fn(&S, &Path) -> T + Sync) -> Vec<T> {
    static FOLDERS: AtomicUsize = AtomicUsize::new(0);
    let folder = FOLDERS.fetch_add(1, Ordering::Relaxed);
    let folder = std::env::temp_dir().join(format!("ums-tui-{}-{folder}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let next = AtomicUsize::new(0);
    let play_some = || {
        let mut played = Vec::new();
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            let Some(session) = sessions.get(i) else {
                return played;
            };
            played.push(play(session, &folder.join(i.to_string())));
        }
    };
    let played = std::thread::scope(|scope| {
        let workers = std::thread::available_parallelism().map_or(1, usize::from);
        let workers: Vec<_> = (0..workers).map(|_| scope.spawn(play_some)).collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().unwrap())
            .collect()
    });
    std::fs::remove_dir_all(&folder).unwrap();
    played
}

#[test]
fn every_recorded_session_replays() {
    let cases = Path::new(env!("CARGO_MANIFEST_DIR")).join("../app-cases");
    let mut inputs: Vec<PathBuf> = std::fs::read_dir(cases)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "in"))
        .collect();
    inputs.sort();
    assert!(!inputs.is_empty());

    let (mut keyed, mut direct, mut failures) = (0, 0, String::new());
    for (input, played) in play_all(&inputs, |i, result| (i.clone(), play(i, result))) {
        match played {
            Ok((k, d)) => {
                keyed += k;
                direct += d;
            }
            Err(problem) => writeln!(failures, "--- {input:?}: {problem}").unwrap(),
        }
    }
    assert!(failures.is_empty(), "{failures}");
    println!("{keyed} lines with key presses, {direct} directly");
    assert!(
        keyed * 100 >= (keyed + direct) * KEYED,
        "only {keyed} of {} lines could be given with key presses",
        keyed + direct
    );
}

#[test]
fn random_keys_do_no_harm() {
    let first: u64 = std::env::var(SEED).map_or(1, |seed| seed.parse().unwrap());
    let seeds: Vec<u64> = (first..first + RANDOM_SESSIONS).collect();
    let played = play_all(&seeds, |seed, result| {
        let seed = seed.to_string();
        run(SEED, OsStr::new(&seed), "2026-12-23", result)
            .map_err(|problem| format!("--- {SEED}={seed}: {problem}"))
    });
    let failures: Vec<String> = played.into_iter().filter_map(Result::err).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
