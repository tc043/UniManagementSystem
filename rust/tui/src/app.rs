//! The state of the interface: the page, the control and the popups. It
//! knows nothing about the terminal, so tests can drive it.

use crate::control::{numbered, Context, Control, Reply, Suggestion, TOP_MENU};
use crate::output::{self, Asks, Line};
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ums::Records;

/// The question for "Press 'R' to retry or ELSE to quit".
const RETRY: &str = "Try again?";

/// What an event led to.
#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    Stay,
    /// The line to give the program.
    Answer(String),
    Quit,
}

/// How far the page is scrolled. The drawing keeps it in range.
#[derive(Debug, Default)]
pub struct Scroll {
    pub down: usize,
    pub right: usize,
    /// How many lines the pane shows, and how far it can scroll.
    pub height: usize,
    pub max_down: usize,
    pub max_right: usize,
}

pub struct App {
    /// What the program printed since its last question.
    printed: String,
    pub records: Option<Records>,
    pub page: Vec<Line>,
    pub scroll: Scroll,
    pub question: String,
    pub control: Control,
    /// The title of the last menu, and what was picked there.
    pub menu: String,
    pub action: String,
    /// Whether the page fills the screen.
    pub zoomed: bool,
    /// Whether the user is asked if they want to leave.
    pub quitting: bool,
    /// The last numbered list. The program asks for a number from it again
    /// after it has cleared the screen.
    numbered: Vec<Suggestion>,
}

impl App {
    pub fn new() -> Self {
        let context = Context {
            records: None,
            page: &[],
            menu: "",
            action: "",
        };
        Self {
            printed: String::new(),
            records: None,
            page: Vec::new(),
            scroll: Scroll::default(),
            question: String::new(),
            control: Control::new(&Asks::Continue, &context),
            menu: String::new(),
            action: String::new(),
            zoomed: false,
            quitting: false,
            numbered: Vec::new(),
        }
    }

    pub fn print(&mut self, text: &str) {
        self.printed.push_str(text);
    }

    /// The program waits for a line: works out what to show.
    pub fn ask(&mut self) {
        let output = output::read(&std::mem::take(&mut self.printed));
        let is_menu = matches!(output.asks, Asks::Menu { .. });
        if output.new_screen || is_menu {
            self.page = output.lines;
            self.scroll.down = 0;
            self.scroll.right = 0;
        } else {
            self.page.extend(output.lines);
            self.scroll.down = usize::MAX;
        }
        self.zoomed = false;
        let list = numbered(&self.page);
        if !list.is_empty() {
            self.numbered = list;
        }
        match &output.asks {
            Asks::Menu { title, .. } => {
                self.menu.clone_from(title);
                self.action.clear();
                self.question.clear();
            }
            Asks::Options { .. } | Asks::Line { .. } => {}
            Asks::Continue => self.question.clear(),
            Asks::Again => {
                if let Control::Entry(entry) = &mut self.control {
                    entry.field.clear();
                    entry.at = 0;
                }
                return;
            }
        }
        self.control = Control::new(
            &output.asks,
            &Context {
                records: self.records.as_ref(),
                page: &self.page,
                menu: &self.menu,
                action: &self.action,
            },
        );
        if let Asks::Options { question, .. } | Asks::Line { question } = &output.asks {
            self.question = tidy_question(question, &self.control);
        }
        if let Control::Entry(entry) = &mut self.control {
            let wants_number = self.question.contains("number of the material");
            if wants_number && !entry.suggestions.iter().any(|s| s.id == "1") {
                entry.suggestions.extend(self.numbered.iter().cloned());
            }
        }
    }

    pub fn is_menu(&self) -> bool {
        self.question.is_empty() && matches!(self.control, Control::List(_))
    }

    pub fn is_top(&self) -> bool {
        self.is_menu() && self.menu == TOP_MENU
    }

    pub fn event(&mut self, event: &Event) -> Step {
        match event {
            Event::Key(key) if key.kind != KeyEventKind::Release => self.key(*key),
            Event::Paste(text) if !self.quitting && !self.zoomed => {
                if let Control::Entry(entry) = &mut self.control {
                    entry.paste(text);
                }
                Step::Stay
            }
            _ => Step::Stay,
        }
    }

    fn key(&mut self, key: KeyEvent) -> Step {
        let ctrl_c =
            key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL);
        if self.quitting {
            match key.code {
                _ if ctrl_c => return Step::Quit,
                KeyCode::Enter | KeyCode::Char('y' | 'Y') => return Step::Quit,
                KeyCode::Esc | KeyCode::Char('n' | 'N') => self.quitting = false,
                _ => {}
            }
            return Step::Stay;
        }
        if ctrl_c || (key.code == KeyCode::Esc && self.is_top() && !self.zoomed) {
            self.quitting = true;
            return Step::Stay;
        }
        if self.zoomed {
            match key.code {
                KeyCode::Tab | KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q') => {
                    self.zoomed = false;
                }
                KeyCode::Up => self.scroll.by(-1),
                KeyCode::Down => self.scroll.by(1),
                KeyCode::Left => self.scroll.right = self.scroll.right.saturating_sub(4),
                KeyCode::Right => self.scroll.right += 4,
                KeyCode::Home => self.scroll.down = 0,
                KeyCode::End => self.scroll.down = usize::MAX,
                KeyCode::PageUp => self.scroll.page(-1),
                KeyCode::PageDown => self.scroll.page(1),
                _ => {}
            }
            return Step::Stay;
        }
        match key.code {
            KeyCode::Tab => {
                self.zoomed = !self.page.is_empty();
                return Step::Stay;
            }
            KeyCode::PageUp => self.scroll.page(-1),
            KeyCode::PageDown => self.scroll.page(1),
            KeyCode::Up if matches!(self.control, Control::Buttons(_)) => self.scroll.by(-1),
            KeyCode::Down if matches!(self.control, Control::Buttons(_)) => self.scroll.by(1),
            _ => {
                if let Some(reply) = self.control.key(key) {
                    return self.answer(reply);
                }
            }
        }
        Step::Stay
    }

    fn answer(&mut self, reply: Reply) -> Step {
        if self.is_menu() {
            // What was above the menu has nothing to do with what comes next.
            self.action = reply.shown;
            self.page.clear();
        } else if !self.question.is_empty() && self.question != RETRY {
            self.page.push(Line::Answer {
                question: self.question.clone(),
                answer: reply.shown,
            });
        }
        Step::Answer(reply.line)
    }
}

impl Scroll {
    fn by(&mut self, lines: isize) {
        self.down = self.down.min(self.max_down).saturating_add_signed(lines);
    }

    fn page(&mut self, pages: isize) {
        let lines = self.height.saturating_sub(1).max(1);
        self.by(pages.saturating_mul(isize::try_from(lines).unwrap_or(1)));
    }
}

/// A question without what the control shows: the colon, the spaces that
/// lined up the console's prompts, and which keys to type for what.
fn tidy_question(question: &str, control: &Control) -> String {
    let mut q = question.trim().trim_end_matches(':').trim();
    if q == "Press 'R' to retry or ELSE to quit" {
        return RETRY.to_string();
    }
    if let (Some(without), Some(at)) = (q.strip_suffix(')'), q.rfind('(')) {
        let hint = &without[at + 1..];
        let is_shown = match control {
            Control::Buttons(_) => true,
            Control::List(_) | Control::Entry(_) => {
                hint.starts_with("or ") || hint.starts_with("0 to ")
            }
        };
        if is_shown {
            q = &q[..at];
        }
    }
    let words: Vec<&str> = q.split_whitespace().collect();
    words.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The question shown for what the program printed.
    fn question(printed: &str) -> String {
        let mut app = App::new();
        app.print(printed);
        app.ask();
        app.question
    }

    #[test]
    fn questions_lose_what_the_control_shows() {
        assert_eq!(question("\nGender (M/F)     : "), "Gender");
        assert_eq!(question("Are you sure? (Yes/No)\n"), "Are you sure?");
        assert_eq!(
            question("Press 'R' to retry or ELSE to quit: "),
            "Try again?"
        );
        assert_eq!(
            question("Enter course code to add (or 'done' to finish): "),
            "Enter course code to add"
        );
        assert_eq!(
            question("Enter Group ID (eg. G0001) : "),
            "Enter Group ID (eg. G0001)"
        );
    }

    fn press(app: &mut App, code: KeyCode) -> Step {
        app.event(&Event::Key(KeyEvent::new(code, KeyModifiers::NONE)))
    }

    #[test]
    fn leaving_is_asked_about() {
        let mut app = App::new();
        app.print("Name: ");
        app.ask();
        let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert_eq!(app.event(&Event::Key(ctrl_c)), Step::Stay);
        assert_eq!(press(&mut app, KeyCode::Char('x')), Step::Stay);
        assert_eq!(press(&mut app, KeyCode::Esc), Step::Stay);
        assert_eq!(press(&mut app, KeyCode::Enter), Step::Answer(String::new()));
        app.event(&Event::Key(ctrl_c));
        assert_eq!(press(&mut app, KeyCode::Enter), Step::Quit);
    }

    #[test]
    fn a_result_goes_when_the_next_thing_is_picked() {
        let mut app = App::new();
        let menu = ":: Top ::\n\n 1. Find\n\nEnter your option: ";
        app.print(&format!("A result\n\n\n{}\n\n\n{menu}", "-".repeat(118)));
        app.ask();
        assert!(app.is_menu());
        assert_eq!(app.page, [Line::Text("A result".to_string())]);
        assert_eq!(
            press(&mut app, KeyCode::Enter),
            Step::Answer("1".to_string())
        );
        app.print("Enter an ID: ");
        app.ask();
        assert_eq!((app.page.len(), app.action.as_str()), (0, "Find"));
    }

    #[test]
    fn a_form_keeps_its_answers_and_a_complaint_asks_again() {
        let mut app = App::new();
        app.print("= Form =\nHow many: ");
        app.ask();
        press(&mut app, KeyCode::Char('x'));
        assert_eq!(
            press(&mut app, KeyCode::Enter),
            Step::Answer("x".to_string())
        );
        app.print("\u{1b}[34mMessage: Please enter a valid number.\u{1b}[0m\n");
        app.ask();
        assert_eq!(app.question, "How many");
        assert_eq!(app.page.len(), 3);
        assert_eq!(press(&mut app, KeyCode::Enter), Step::Answer(String::new()));
    }
}
