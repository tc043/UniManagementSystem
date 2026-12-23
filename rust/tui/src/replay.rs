//! Plays every recorded session of the Java program (`rust/app-cases`)
//! through the interface, with key presses, and checks that the program did
//! what the Java did: the same text, exit status and data file. The text is
//! put together from what the interface is shown and asked, so nothing may get
//! lost on the way. Every screen is drawn at several sizes.
//!
//! A line that no key press can give, such as a letter where there is a menu,
//! goes to the program directly. [`KEYED`] says how many must not need that.
//!
//! A second test looks at what single questions offer, and a third presses
//! random keys, to find a crash or a dead end.

use crate::app::{App, Step};
use crate::control::{Control, Pick};
use crate::view;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::Terminal;
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use ums::{FrontEnd, Kind, Question, Records, Saving, Show};

/// The least percentage of recorded lines that key presses must give.
const KEYED: usize = 98;
/// The questions with nothing to offer: they want a new name, code or number.
/// Any other gets a list, buttons, suggestions or the old value.
const BARE: [&str; 15] = [
    "Age (18 to 100)",
    "Enter Course Code (Format: XXXX1234)",
    "Enter Course Name",
    "Enter Credit Hour(s)",
    "Enter New Capacity For Merged Group",
    "Enter Price(RM)",
    "Enter Programme ID (Format: XXX)",
    "Enter Programme Name",
    "Enter the number of elective courses you want to select",
    "Enter tutor age",
    "High School CGPA",
    "Number of group to add",
    "Registrant Email",
    "Registrant Name",
    "Tutor Name",
];
const SIZES: [(u16, u16); 5] = [(80, 24), (150, 45), (44, 12), (100, 30), (20, 5)];
/// The smallest of them that has room for everything that matters.
const SMALLEST: usize = 2;
/// What the interface offers at the question after these lines. The choice
/// that Enter gives is in brackets.
const OFFERS: [(&str, &str); 25] = [
    // Not what the program would refuse.
    ("1 2 1", "Enter student ID: [S000005] S000006 S000007 S000008 S000009 S000010 S000011 S000012"),
    ("1 2 1 S000005 2 BAET6666", "Enter course code: [BAET2222]"),
    ("2 1 1 1 ABC NEW y 2", "Enter Programme ID to remove: [ABC]"),
    ("2 1 2 2", "Enter the Course Code to remove: [BACS3333] BACS6666"),
    ("2 1 1 5 RDS", "Enter course code to add: [done] BACS3333 BACS5555 BACS6666"),
    ("2 1 2 4 1 BACS1111 1", "Enter the number of the material to add: [done] 2 3 4 5 6"),
    ("3 1 1 1 RDS 2 y 3 RDS G0001", "Enter Group ID: [G0005] G0006"),
    ("3 1 1 1 RDS 2 y 5 4 2 3 RDS G0001 S000001", "Enter Group ID: [G0005] G0006"),
    ("3 1 2 1 RDS G0001 S000001 y 2 RDS G0001", "Enter Student ID: [S000002]"),
    ("4 1 1 T0001", "Enter Tutorial group No: [G0002] G0003 G0004"),
    ("4 2 1 T0001", "Enter course Id: [BACS2222] BACS3333 BACS4444 BACS5555 BACS6666 BAET2222 BAET3333 BAET5555 BAET6666"),
    ("3 1 1 1 RDS 1 y 5 4 4 4 2 2", "Enter Tutorial group No: [G0001] G0002 G0003 G0004 G0005"),
    ("3 1 1 1 RDS 1 y 5 4 4 4 2 2 G0005", "Enter Course Code: [BACS1111]"),
    ("4 2 2 G0001 BACS1111 T0001 y 2", "Enter Tutorial group No: [G0002] G0003 G0004"),
    ("4 2 2 G0001 BACS1111", "Enter Tutor Id: [T0001] T0002"),
    ("4 1 5 ANN 30 F", "Education Level: [Degree] Master Doctorate"),
    ("4 1 6", "Enter Tutor Id: [T0001] T0002 T0003 T0004 T0005 T0006"),
    // Nothing goes, and nobody is rejected, unless the user says so.
    ("2 1 2 4 1 BACS1111 1 3 done 2 BACS1111", "Enter the number of the material to remove: [cancel] 1 2"),
    ("1 1 3 2 S000001", "Please confirm your action. Proceed?: Yes [No], Esc: No"),
    ("3 1 1 1 RDS 2 y 3 RDS G0001 G0005 30", "Please confirm your action. Proceed?: Yes [No], Esc: No"),
    ("4 1 6 T0001", "Please confirm your action. Proceed?: Yes [No], Esc: No"),
    ("1 1 1 1 ALICE a@b.com RDS F 3.5 y y 2", "Approve registrant?: [Approve] Reject"),
    // Old values, and no course that was removed.
    ("2 1 1 3 RDS", "Enter new Programme ID (Format: XXX) (current: RDS): [RDS]"),
    ("3 1 1 4 RDS G0001", "Enter new capacity (current: 24): [24]"),
    ("2 1 2 2 BACS3333 yes 7 3 6 1 2 4 0 0 0 0", "Enter course codes (separated by commas) to filter: [all] BACS1111 BACS2222 BACS4444 BACS5555 BACS6666 BAET1111 BAET2222 BAET3333 BAET4444 BAET5555 BAET6666"),
];
/// How many random sessions to play, and how many answers each may give.
const RANDOM_SESSIONS: u64 = 40;
const RANDOM_ANSWERS: usize = 150;
/// Tells the test's own process which case to play, or which random session,
/// and where to write.
const CASE: &str = "UMS_TUI_CASE";
const SEED: &str = "UMS_TUI_SEED";
const RESULT: &str = "UMS_TUI_RESULT";
/// The program's data file, in the folder it runs in.
const DATA: &str = "ums-data.txt";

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
    /// What the console would have printed.
    printed: String,
    result: PathBuf,
    keyed: usize,
    direct: usize,
    /// The questions that got a bare field.
    bare: BTreeSet<String>,
}

impl Player {
    fn draw(&mut self) {
        for terminal in &mut self.terminals {
            terminal
                .draw(|frame| view::draw(frame, &mut self.app))
                .unwrap();
        }
        // Enter must not give something that is out of sight.
        let gives_choice = match &self.app.control {
            Control::List(_) | Control::Buttons(_) => true,
            Control::Entry(entry) => !entry.matches().is_empty(),
        };
        if gives_choice && !self.app.zoomed {
            let cells = self.terminals[SMALLEST].backend().buffer().content();
            let is_shown = cells.iter().any(|cell| Some(cell.bg) == view::PICKED.bg);
            assert!(is_shown, "{}: the choice is hidden", self.app.question);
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
                let is_given = match entry.matches().first() {
                    Some(suggestion) => same(&suggestion.answer, line),
                    None => entry.field.text() == line,
                };
                if !is_given {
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

/// Whether the program takes both lines for the same choice.
fn same(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

/// The item that stands for `line`. The one with no answer stands for all the
/// rest, as it does for the program.
fn item_for(pick: &Pick, line: &str) -> Option<usize> {
    let find = |line: &str| pick.items.iter().position(|i| same(&i.answer, line));
    let short = match line.trim().to_lowercase().as_str() {
        "yes" => "y",
        "no" | "" => "n",
        _ => line,
    };
    find(line).or_else(|| find(short)).or_else(|| find(""))
}

/// The question, and what answers it. Of a field that is its text, or else
/// its suggestions.
fn offer(app: &App) -> String {
    let (labels, at, back) = match &app.control {
        Control::List(pick) | Control::Buttons(pick) => {
            let labels = pick.items.iter().map(|i| i.label.clone()).collect();
            (labels, pick.at, pick.back)
        }
        Control::Entry(entry) if entry.field.is_empty() => {
            let ids = entry.suggestions.iter().map(|s| s.id.clone()).collect();
            (ids, 0, None)
        }
        Control::Entry(entry) => (vec![entry.field.text()], 0, None),
    };
    let mut labels: Vec<String> = labels;
    let esc = back.map_or(String::new(), |i| format!(", Esc: {}", labels[i]));
    if let Some(label) = labels.get_mut(at) {
        *label = format!("[{label}]");
    }
    format!("{}: {}{esc}", app.question, labels.join(" "))
}

/// Whether the control only takes what is typed.
fn is_bare(control: &Control) -> bool {
    match control {
        Control::List(_) | Control::Buttons(_) => false,
        Control::Entry(entry) => entry.suggestions.is_empty() && entry.field.is_empty(),
    }
}

impl FrontEnd for Player {
    fn start(&mut self, records: Records) {
        self.app.records = Some(records);
    }

    fn show(&mut self, what: Show, text: &str, console: &str) {
        self.printed.push_str(console);
        self.app.show(what, text);
    }

    fn ask(&mut self, question: &Question, saving: Saving) -> Option<String> {
        self.printed.push_str(&question.console);
        self.app.saving = saving;
        self.app.ask(question);
        self.draw();
        // There may be no record to pick, but the program said it wants one.
        if is_bare(&self.app.control) && !matches!(question.kind, Kind::Id | Kind::Ids) {
            self.bare.insert(question.text.clone());
        }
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
        let bare: Vec<String> = std::mem::take(&mut self.bare).into_iter().collect();
        let result = format!(
            "{} {}\n{}\n{}\n{}",
            self.keyed,
            self.direct,
            bare.join("\t"),
            offer(&self.app),
            self.printed
        );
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
        bare: BTreeSet::new(),
    }));
}

/// Runs `play_one` in a process of its own, in `folder`, which has to be
/// there. Returns the exit status, and what `play_one` wrote.
fn run(variable: &str, value: &OsStr, today: &str, folder: &Path) -> Result<(i32, String), String> {
    let result = folder.with_extension("result");
    let process = Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "replay::play_one"])
        .current_dir(folder)
        .env(variable, value)
        .env(RESULT, &result)
        .env("UMS_TODAY", today)
        .env_remove("UMS_DATA")
        .output()
        .unwrap();
    match (process.status.code(), std::fs::read_to_string(result)) {
        // The test itself fails with 101.
        (Some(status @ (0 | 1)), Ok(result)) => Ok((status, result)),
        _ => {
            let out = String::from_utf8_lossy(&process.stdout).into_owned();
            Err(out + &String::from_utf8_lossy(&process.stderr))
        }
    }
}

/// How a recorded session went.
#[derive(Default)]
struct Played {
    keyed: usize,
    direct: usize,
    bare: BTreeSet<String>,
}

fn play(input: &Path, folder: &Path) -> Result<Played, String> {
    let read = |ext: &str| std::fs::read_to_string(input.with_extension(ext)).unwrap();
    let data = folder.join(DATA);
    if input.with_extension("data").exists() {
        std::fs::copy(input.with_extension("data"), &data).unwrap();
    }
    let (status, result) = run(CASE, input.as_os_str(), read("today").trim(), folder)?;
    let mut parts = result.splitn(4, '\n');
    let mut part = || parts.next().unwrap();
    let (counts, bare, _, printed) = (part(), part(), part(), part());
    same_bytes("the output", read("out").as_bytes(), printed.as_bytes())?;
    let expected = read("exit");
    let expected = expected.lines().next().unwrap().trim();
    if status.to_string() != expected {
        return Err(format!("exit status {status}, expected {expected}"));
    }
    match (input.with_extension("saved").exists(), data.exists()) {
        (true, true) => {
            // A damaged file may hold any bytes.
            let expected = std::fs::read(input.with_extension("saved")).unwrap();
            same_bytes("the data file", &expected, &std::fs::read(data).unwrap())?;
        }
        (false, false) => {}
        (_, is_there) => return Err(format!("is there a data file: {is_there}")),
    }
    let (keyed, direct) = counts.split_once(' ').unwrap();
    Ok(Played {
        keyed: keyed.parse().unwrap(),
        direct: direct.parse().unwrap(),
        bare: bare
            .split('\t')
            .filter(|question| !question.is_empty())
            .map(str::to_string)
            .collect(),
    })
}

fn same_bytes(what: &str, expected: &[u8], given: &[u8]) -> Result<(), String> {
    if expected == given {
        return Ok(());
    }
    let expected = String::from_utf8_lossy(expected);
    let given = String::from_utf8_lossy(given);
    let mut lines = expected.lines().zip(given.lines()).enumerate();
    let first = lines.find(|(_, (e, g))| e != g);
    Err(format!("{what} differs, first at {first:?}"))
}

/// Plays each of `sessions`, as many at a time as there are processors, with
/// an empty folder for each.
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
            let folder = folder.join(i.to_string());
            std::fs::create_dir(&folder).unwrap();
            played.push(play(session, &folder));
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

    let (mut all, mut failures) = (Played::default(), String::new());
    for (input, played) in play_all(&inputs, |i, folder| (i.clone(), play(i, folder))) {
        match played {
            Ok(played) => {
                all.keyed += played.keyed;
                all.direct += played.direct;
                all.bare.extend(played.bare);
            }
            Err(problem) => writeln!(failures, "--- {input:?}: {problem}").unwrap(),
        }
    }
    assert!(failures.is_empty(), "{failures}");
    let lines = all.keyed + all.direct;
    println!("{} of {lines} lines with key presses", all.keyed);
    assert!(
        all.keyed * 100 >= lines * KEYED,
        "only {} of {lines} lines could be given with key presses",
        all.keyed
    );
    let bare: Vec<&str> = all.bare.iter().map(String::as_str).collect();
    assert_eq!(bare, BARE, "the questions with a bare field");
}

#[test]
fn only_what_the_program_takes_is_offered() {
    let played = play_all(&OFFERS, |(lines, expected), folder| {
        let input = folder.with_extension("in");
        std::fs::write(&input, lines.replace(' ', "\n")).unwrap();
        let (_, result) = run(CASE, input.as_os_str(), "2026-12-23", folder)?;
        let offered = result.lines().nth(2).unwrap();
        if offered == *expected {
            return Ok(());
        }
        Err(format!(
            "--- {lines}\n  offers {offered}\n  not    {expected}"
        ))
    });
    let failures: Vec<String> = played.into_iter().filter_map(Result::err).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn random_keys_do_no_harm() {
    let first: u64 = std::env::var(SEED).map_or(1, |seed| seed.parse().unwrap());
    let seeds: Vec<u64> = (first..first + RANDOM_SESSIONS).collect();
    let played = play_all(&seeds, |seed, folder| {
        let seed = seed.to_string();
        run(SEED, OsStr::new(&seed), "2026-12-23", folder)
            .map_err(|problem| format!("--- {SEED}={seed}: {problem}"))
    });
    let failures: Vec<String> = played.into_iter().filter_map(Result::err).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
