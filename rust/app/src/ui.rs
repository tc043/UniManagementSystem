//! The original `utility` package: `UI` helpers and `Menu`. Java has no
//! counterpart for [`Show`] and [`Question`]: they say what the program shows
//! and what it asks, for a front end. The console prints only the text.

use crate::java::io;
use crate::java::num::parse_int;
use crate::java::text::{left, trim, upper};

/// What the program shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Show {
    /// A new screen begins.
    Screen,
    Title,
    /// A title inside a screen.
    Heading,
    Message,
    /// A menu was left.
    Exit,
    /// All the rest: tables, reports, details.
    Text,
}

/// What a question wants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// The number of an option. The last one leaves the menu.
    Menu { title: String, options: Vec<String> },
    /// Enter, to go on.
    Enter,
    /// `yes`, or anything else for no.
    YesNo {
        yes: String,
        /// Whether yes takes something away.
        removes: bool,
    },
    /// `R` to try the last question again, or anything else to give up.
    Retry,
    /// What to do next: one of the choices.
    Step,
    /// One of the choices.
    Value,
    /// Any text.
    Text,
    /// A number. A choice is a number with a meaning of its own.
    Number,
    /// An ID, or a word that stands for something else: one of the choices.
    Id,
    /// Some of the choices, separated by commas.
    Ids,
}

/// A line that a question takes, and words to tell it by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub answer: String,
    pub label: String,
}

impl Choice {
    pub fn new(answer: &str, label: &str) -> Self {
        Self {
            answer: answer.to_string(),
            label: label.to_string(),
        }
    }
}

/// A question. Everything the program reads is the answer to one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    pub text: String,
    /// What the console prints for it.
    pub console: String,
    pub kind: Kind,
    /// In the order to offer them.
    pub choices: Vec<Choice>,
    /// The value that the answer replaces, or nothing.
    pub current: String,
}

impl Question {
    /// `end` is what the console prints after the question: what to type, and
    /// the colon.
    pub fn new(text: &str, end: &str, kind: Kind) -> Self {
        Self {
            text: trim(text),
            console: format!("{text}{end}"),
            kind,
            choices: Vec::new(),
            current: String::new(),
        }
    }

    /// Adds choices.
    pub fn with(mut self, choices: Vec<Choice>) -> Self {
        self.choices.extend(choices);
        self
    }

    /// Adds one choice.
    pub fn or(mut self, answer: &str, label: &str) -> Self {
        self.choices.push(Choice::new(answer, label));
        self
    }

    pub fn current(mut self, value: &str) -> Self {
        self.current = value.to_string();
        self
    }

    /// Asks, and returns the line as it was typed.
    pub fn ask(&self) -> String {
        io::ask(self)
    }
}

/// Asks a question that has no choices.
pub fn ask(text: &str, end: &str, kind: Kind) -> String {
    Question::new(text, end, kind).ask()
}

/// Asks a question that only `Y` answers with yes.
pub fn ask_y(text: &str, removes: bool) -> bool {
    let yes = "Y".to_string();
    let line = ask(text, " (Y/Else): ", Kind::YesNo { yes, removes });
    upper(&trim(&line)) == "Y"
}

/// Asks for one of `options` by its number: `[1]First`, `[2]Second` and so
/// on. Anything else leaves, which the console calls `leave`.
pub fn choose(options: &[&str], leave: &str) -> String {
    let mut list = String::new();
    let mut choices = Vec::new();
    for (i, option) in options.iter().enumerate() {
        let number = (i + 1).to_string();
        list.push_str(&format!("[{number}]{option}\n"));
        choices.push(Choice::new(&number, option));
    }
    let mut question = Question::new("Enter your selection", ": ", Kind::Step)
        .with(choices)
        .or("", "Back");
    question.console = format!("{list}[Else]{leave}\n{}", question.console);
    question.ask()
}

fn title_line(title: &str) -> String {
    format!(":: {title} ::\n\n")
}

/// `UI.title(title)`.
pub fn title(title: &str) {
    io::show(Show::Title, title, &title_line(title));
}

/// A title inside a screen: `= title =`.
pub fn heading(title: &str) {
    io::show(Show::Heading, title, &format!("= {title} =\n"));
}

/// `UI.nextSlide()`.
pub fn next_slide() {
    let line = format!("\n\n{}\n\n\n", "-".repeat(118));
    io::show(Show::Screen, "", &line);
}

/// `UI.exit()`.
pub fn exit() {
    io::show(Show::Exit, "", &message_line("Exit...\n"));
}

/// `UI.truncateString(str, maxLength)`.
pub fn truncate_string(s: &str, max_length: usize) -> String {
    if crate::java::text::jlen(s) > max_length {
        format!(
            "{}...",
            crate::java::text::substring(s, 0, max_length.saturating_sub(3))
        )
    } else {
        s.to_string()
    }
}

/// `UI.confirmUI(s)`.
pub fn confirm_ui(s: &str) -> bool {
    confirm(s, false)
}

/// `UI.confirmUI(s)`, where yes takes something away.
pub fn confirm_removal_ui(s: &str) -> bool {
    confirm(s, true)
}

fn confirm(s: &str, removes: bool) -> bool {
    io::println(s);
    let confirmed = ask_y("Please confirm your action. Proceed?", removes);
    if confirmed {
        message("Action Confirmed.\n");
    }
    confirmed
}

fn message_line(s: &str) -> String {
    let end = if s.ends_with('\n') { "" } else { "\n" };
    format!("\u{1b}[34mMessage: {s}\u{1b}[0m{end}")
}

/// `UI.message(s)`.
pub fn message(s: &str) {
    io::show(Show::Message, s, &message_line(s));
}

/// A message that the console prints like any other text.
pub fn note(s: &str) {
    io::show(Show::Message, s, &format!("{s}\n"));
}

/// `UI.pressToCont()`.
pub fn press_to_cont() {
    let line = message_line("Press Enter to continue...");
    ask("", &line, Kind::Enter);
}

/// `utility.Menu`.
pub struct Menu {
    title: String,
    options: Vec<String>,
}

impl Menu {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            options: Vec::new(),
        }
    }

    pub fn add(&mut self, option: &str) {
        self.options.push(option.to_string());
    }

    /// Builds a menu from a title and its options.
    pub fn of(title: &str, options: &[&str]) -> Self {
        let mut menu = Self::new(title);
        for o in options {
            menu.add(o);
        }
        menu
    }

    /// The title, the options in two columns, and the prompt.
    fn question(&self) -> Question {
        let mut left_col = String::new();
        let mut right_col = String::new();
        for (i, option) in self.options.iter().enumerate() {
            let formatted = format!("{:>2}. {option}", i + 1);
            if i % 2 == 0 {
                left_col.push_str(&formatted);
                left_col.push('\n');
            } else {
                right_col.push_str(&formatted);
                right_col.push('\n');
            }
        }
        let left_lines = crate::java::text::split(&left_col, "\n");
        let right_lines = crate::java::text::split(&right_col, "\n");
        let mut console = title_line(&self.title);
        for i in 0..left_lines.len().max(right_lines.len()) {
            let l = left_lines.get(i).map_or("", String::as_str);
            let r = right_lines.get(i).map_or("", String::as_str);
            console.push_str(&format!("{}{r}\n", left(l, 50)));
        }
        console.push_str("\nEnter your option: ");
        let kind = Kind::Menu {
            title: self.title.clone(),
            options: self.options.clone(),
        };
        Question::new("", &console, kind)
    }

    /// `displayAndGetChoice()`. Whatever the last choice changed is saved now.
    pub fn display_and_get_choice(&self) -> i32 {
        crate::data_file::save();
        let n = i32::try_from(self.options.len()).unwrap_or(i32::MAX);
        loop {
            next_slide();
            if let Ok(choice) = parse_int(&trim(&self.question().ask())) {
                if (1..=n).contains(&choice) {
                    return choice;
                }
                message(&format!(
                    "Invalid option, please enter a number between 1 and {n}."
                ));
            } else {
                message("Invalid input, please enter a number.");
            }
        }
    }
}
