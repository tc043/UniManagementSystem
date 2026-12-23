//! Reads what the program printed since its last question: which screens it
//! showed, and what it asks now.
//!
//! The program was written for a console, so all it has is text. The text is
//! regular enough to read back: `ui.rs` prints every screen break, menu and
//! message in one fixed form.

/// `ui::next_slide()`.
fn screen_break() -> String {
    format!("\n\n{}\n\n\n", "-".repeat(118))
}

const MESSAGE: &str = "\u{1b}[34mMessage: ";
const MESSAGE_END: &str = "\u{1b}[0m";
const MENU_PROMPT: &str = "\nEnter your option: ";
const PRESS_ENTER: &str = "Press Enter to continue...";

/// One line to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    Text(String),
    /// A `:: title ::` or `= title =`.
    Heading(String),
    Message(String),
    /// A question that has been answered.
    Answer {
        question: String,
        answer: String,
    },
    /// Where one screen ended and the next began.
    Break,
}

/// What the program waits for.
#[derive(Debug, PartialEq, Eq)]
pub enum Asks {
    Menu {
        title: String,
        options: Vec<String>,
    },
    /// `[1]One`, `[2]Two`, `[Else]Exit`, then a question.
    Options {
        question: String,
        options: Vec<(String, String)>,
    },
    Line {
        question: String,
    },
    /// The last question again: the program printed only a complaint.
    Again,
    Continue,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Output {
    /// Whether the program moved on to a new screen.
    pub new_screen: bool,
    pub lines: Vec<Line>,
    pub asks: Asks,
}

pub fn read(text: &str) -> Output {
    let screen_break = screen_break();
    let mut screens: Vec<&str> = text.split(screen_break.as_str()).collect();
    let new_screen = screens.len() > 1;
    let last = screens.pop().unwrap_or_default();

    let mut blocks: Vec<Vec<Line>> = screens.into_iter().map(|s| tidy(lines(s))).collect();
    let asks = if let Some(menu) = read_menu(last) {
        menu
    } else {
        let mut rest = lines(last);
        let asks = take_question(&mut rest, !last.ends_with('\n'));
        blocks.push(tidy(rest));
        asks
    };

    let mut shown = Vec::new();
    for block in blocks.into_iter().filter(|b| !b.is_empty()) {
        if !shown.is_empty() {
            shown.push(Line::Break);
        }
        shown.extend(block);
    }
    Output {
        new_screen,
        lines: shown,
        asks,
    }
}

/// `Menu::display_and_get_choice()`: a title, two columns of numbered
/// options, and the prompt.
fn read_menu(screen: &str) -> Option<Asks> {
    let (title, rest) = screen.strip_prefix(":: ")?.split_once(" ::\n\n")?;
    let rows = rest.strip_suffix(MENU_PROMPT)?;
    let mut options = Vec::new();
    for row in rows.lines() {
        let left = row.strip_prefix(&number(options.len() + 1))?;
        match left.split_once(&number(options.len() + 2)) {
            Some((left, right)) => {
                options.push(left.trim().to_string());
                options.push(right.trim().to_string());
            }
            None => options.push(left.trim().to_string()),
        }
    }
    (!options.is_empty()).then(|| Asks::Menu {
        title: title.trim().to_string(),
        options,
    })
}

fn number(n: usize) -> String {
    format!("{n:>2}. ")
}

/// Splits text into lines and messages. A message can span lines, so it is
/// cut out first.
fn lines(text: &str) -> Vec<Line> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(MESSAGE) {
        plain_lines(before, &mut found);
        let (message, after) = after.split_once(MESSAGE_END).unwrap_or((after, ""));
        found.push(Line::Message(message.trim().to_string()));
        rest = after.strip_prefix('\n').unwrap_or(after);
    }
    plain_lines(rest, &mut found);
    found
}

fn plain_lines(text: &str, found: &mut Vec<Line>) {
    for line in text.lines() {
        let line = line.replace('\t', "    ");
        let trimmed = line.trim();
        let heading = trimmed
            .strip_prefix(":: ")
            .and_then(|l| l.strip_suffix(" ::"))
            .or_else(|| {
                trimmed
                    .strip_prefix("= ")
                    .and_then(|l| l.strip_suffix(" ="))
            });
        found.push(if let Some(heading) = heading {
            Line::Heading(heading.trim().to_string())
        } else if let Some(message) = trimmed.strip_prefix("Message: ") {
            Line::Message(message.to_string())
        } else {
            Line::Text(line.trim_end().to_string())
        });
    }
}

fn is_blank(line: &Line) -> bool {
    matches!(line, Line::Text(t) if t.is_empty())
}

/// Takes the question off the end of the lines. `open` is whether the
/// program left the cursor on the last line.
fn take_question(lines: &mut Vec<Line>, open: bool) -> Asks {
    while lines.last().is_some_and(is_blank) {
        lines.pop();
    }
    match lines.last() {
        Some(Line::Message(m)) if m == PRESS_ENTER => {
            lines.pop();
            return Asks::Continue;
        }
        Some(Line::Message(_)) if !open => return Asks::Again,
        _ => {}
    }
    let question = match lines.pop() {
        Some(Line::Text(t) | Line::Heading(t) | Line::Message(t)) => t.trim().to_string(),
        Some(line @ (Line::Answer { .. } | Line::Break)) => {
            lines.push(line);
            return Asks::Again;
        }
        None => return Asks::Again,
    };
    let mut options = Vec::new();
    while let Some(Line::Text(t)) = lines.last() {
        let Some((key, label)) = t.strip_prefix('[').and_then(|t| t.split_once(']')) else {
            break;
        };
        options.insert(0, (key.to_string(), label.trim().to_string()));
        lines.pop();
    }
    if options.is_empty() {
        Asks::Line { question }
    } else {
        Asks::Options { question, options }
    }
}

/// Drops the blank lines around a block, repeated ones inside it, and the
/// note that a menu was left.
fn tidy(lines: Vec<Line>) -> Vec<Line> {
    let mut kept: Vec<Line> = Vec::new();
    for line in lines {
        let skip = match &line {
            Line::Message(m) => m == "Exit...",
            _ => is_blank(&line) && kept.last().is_none_or(is_blank),
        };
        if !skip {
            kept.push(line);
        }
    }
    while kept.last().is_some_and(is_blank) {
        kept.pop();
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(t: &str) -> Line {
        Line::Text(t.to_string())
    }

    #[test]
    fn a_menu_after_a_result() {
        let menu = format!(
            "\u{1b}[34mMessage: Exit...\n\u{1b}[0m| A | B |\n{}:: Top | Sub ::\n\n 1. One{} 2. Two\n 3. Exit{}\n\nEnter your option: ",
            screen_break(),
            " ".repeat(43),
            " ".repeat(42)
        );
        assert_eq!(
            read(&menu),
            Output {
                new_screen: true,
                lines: vec![text("| A | B |")],
                asks: Asks::Menu {
                    title: "Top | Sub".to_string(),
                    options: vec!["One".into(), "Two".into(), "Exit".into()],
                },
            }
        );
    }

    #[test]
    fn a_question_on_an_open_line() {
        let out = read("= Details =\n\nProgramme List   :\n- RDS: Data\nChosen Program ID: ");
        assert!(!out.new_screen);
        assert_eq!(out.lines.len(), 4);
        assert_eq!(out.lines[0], Line::Heading("Details".to_string()));
        assert_eq!(
            out.asks,
            Asks::Line {
                question: "Chosen Program ID:".to_string()
            }
        );
    }

    #[test]
    fn a_question_on_its_own_line() {
        assert_eq!(
            read("\u{1b}[34mMessage: Bad.\u{1b}[0m\nEnter Course Name: \n"),
            Output {
                new_screen: false,
                lines: vec![Line::Message("Bad.".to_string())],
                asks: Asks::Line {
                    question: "Enter Course Name:".to_string()
                },
            }
        );
    }

    #[test]
    fn a_complaint_alone_asks_again() {
        let out = read("\u{1b}[34mMessage: Please enter a valid number.\u{1b}[0m\n");
        assert_eq!(out.asks, Asks::Again);
        assert_eq!(out.lines.len(), 1);
        assert_eq!(read("").asks, Asks::Again);
    }

    #[test]
    fn press_enter_and_bracketed_options() {
        let out = read("Report\n\u{1b}[34mMessage: Press Enter to continue...\u{1b}[0m\n");
        assert_eq!(out.asks, Asks::Continue);
        assert_eq!(out.lines, vec![text("Report")]);
        let out = read("*Sorted*\n[1]All\n[Else]Exit\nEnter your selection: ");
        assert_eq!(out.lines, vec![text("*Sorted*")]);
        assert_eq!(
            out.asks,
            Asks::Options {
                question: "Enter your selection:".to_string(),
                options: vec![("1".into(), "All".into()), ("Else".into(), "Exit".into())],
            }
        );
    }
}
