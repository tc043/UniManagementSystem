//! The state of the interface: the page, the control and the popups. It
//! knows nothing about the terminal, so tests can drive it.

use crate::control::{Control, Reply};
use crate::page::{Line, Shown};
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ums::{Kind, Question, Records, Saving, Show};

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
    /// What the program showed since its last question.
    shown: Shown,
    pub records: Option<Records>,
    pub page: Vec<Line>,
    pub scroll: Scroll,
    /// What the program waits for, how to put it, and what answers it.
    kind: Kind,
    pub question: String,
    pub control: Control,
    /// The title of the first menu, which is the top one, and of the last
    /// one, and what was picked there.
    top: String,
    pub menu: String,
    pub action: String,
    /// Whether the page fills the screen.
    pub zoomed: bool,
    /// Whether the user is asked if they want to leave.
    pub quitting: bool,
    pub saving: Saving,
}

impl App {
    pub fn new() -> Self {
        Self {
            shown: Shown::default(),
            records: None,
            page: Vec::new(),
            scroll: Scroll::default(),
            kind: Kind::Enter,
            question: String::new(),
            control: Control::new(&Question::new("", "", Kind::Enter), false),
            top: String::new(),
            menu: String::new(),
            action: String::new(),
            zoomed: false,
            quitting: false,
            saving: Saving::Off,
        }
    }

    pub fn show(&mut self, what: Show, text: &str) {
        self.shown.add(what, text);
    }

    /// The messages since the last question. If there is no next one, the
    /// page never shows them.
    pub fn unseen(&mut self) -> Vec<String> {
        let (_, lines) = self.shown.take();
        let mut messages = Vec::new();
        for line in lines {
            if let Line::Message(message) = line {
                messages.push(message);
            }
        }
        messages
    }

    /// The program waits for an answer: works out what to show.
    pub fn ask(&mut self, question: &Question) {
        let (new_screen, lines) = self.shown.take();
        if new_screen {
            self.page = lines;
            self.scroll.down = 0;
            self.scroll.right = 0;
        } else {
            self.page.extend(lines);
            self.scroll.down = usize::MAX;
        }
        self.zoomed = false;
        if let Kind::Menu { title, .. } = &question.kind {
            self.menu.clone_from(title);
            self.action.clear();
            if self.top.is_empty() {
                self.top.clone_from(title);
            }
        }
        self.kind = question.kind.clone();
        self.control = Control::new(question, self.is_top());
        self.question = match &question.kind {
            Kind::Menu { .. } | Kind::Enter => String::new(),
            Kind::Retry => "Try again?".to_string(),
            _ if question.current.is_empty() => question.text.clone(),
            _ => format!("{} (current: {})", question.text, question.current),
        };
    }

    pub fn is_menu(&self) -> bool {
        matches!(self.kind, Kind::Menu { .. })
    }

    pub fn is_top(&self) -> bool {
        self.is_menu() && self.menu == self.top
    }

    /// Whether the page is longer than its pane.
    pub fn scrolls(&self) -> bool {
        !self.page.is_empty() && self.scroll.max_down > 0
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
            KeyCode::Home if self.scrolls() && !self.control.has_ends() => self.scroll.down = 0,
            KeyCode::End if self.scrolls() && !self.control.has_ends() => {
                self.scroll.down = usize::MAX;
            }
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
        match self.kind {
            Kind::Menu { .. } => {
                // What was above the menu has nothing to do with what comes next.
                self.action = reply.shown;
                self.page.clear();
            }
            Kind::Enter | Kind::Retry => {}
            _ => self.page.push(Line::Answer {
                question: self.question.clone(),
                answer: reply.shown,
            }),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn press(app: &mut App, code: KeyCode) -> Step {
        app.event(&Event::Key(KeyEvent::new(code, KeyModifiers::NONE)))
    }

    fn menu(title: &str) -> Question {
        let kind = Kind::Menu {
            title: title.to_string(),
            options: vec!["Find".to_string(), "Exit".to_string()],
        };
        Question::new("", "", kind)
    }

    fn answer(line: &str) -> Step {
        Step::Answer(line.to_string())
    }

    #[test]
    fn leaving_is_asked_about() {
        let mut app = App::new();
        app.ask(&Question::new("Name", "", Kind::Text));
        let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert_eq!(app.event(&Event::Key(ctrl_c)), Step::Stay);
        assert_eq!(press(&mut app, KeyCode::Char('x')), Step::Stay);
        assert_eq!(press(&mut app, KeyCode::Esc), Step::Stay);
        assert_eq!(press(&mut app, KeyCode::Enter), answer(""));
        app.event(&Event::Key(ctrl_c));
        assert_eq!(press(&mut app, KeyCode::Enter), Step::Quit);
    }

    #[test]
    fn esc_leaves_a_menu_and_asks_at_the_top() {
        let mut app = App::new();
        app.ask(&menu("Top"));
        assert_eq!(press(&mut app, KeyCode::Esc), Step::Stay);
        assert!(app.quitting);
        app.quitting = false;
        app.ask(&menu("Sub"));
        assert_eq!(press(&mut app, KeyCode::Esc), answer("2"));
        app.ask(&menu("Top"));
        assert_eq!(press(&mut app, KeyCode::Char('1')), answer("1"));
        assert_eq!(app.action, "Find");
    }

    #[test]
    fn a_result_goes_when_the_next_thing_is_picked() {
        let mut app = App::new();
        app.show(Show::Text, "A result\n");
        app.show(Show::Screen, "");
        app.ask(&menu("Top"));
        assert!(app.is_menu());
        assert_eq!(app.page, [Line::Text("A result".to_string())]);
        assert_eq!(press(&mut app, KeyCode::Enter), answer("1"));
        app.ask(&Question::new("Enter an ID", "", Kind::Id));
        assert_eq!((app.page.len(), app.action.as_str()), (0, "Find"));
    }

    #[test]
    fn a_form_keeps_its_answers_but_not_a_retry() {
        let mut app = App::new();
        let how_many = Question::new("How many", ": ", Kind::Number).current("2");
        app.show(Show::Title, "Form");
        app.ask(&how_many);
        assert_eq!(app.question, "How many (current: 2)");
        press(&mut app, KeyCode::Char('x'));
        assert_eq!(press(&mut app, KeyCode::Enter), answer("2x"));
        app.show(Show::Message, "Please enter a valid number.");
        app.ask(&Question::new("Press 'R'", "", Kind::Retry));
        assert_eq!((app.question.as_str(), app.page.len()), ("Try again?", 3));
        assert_eq!(press(&mut app, KeyCode::Enter), answer("R"));
        app.ask(&how_many);
        assert_eq!(app.page.len(), 3);
    }

    #[test]
    fn the_last_messages_are_not_lost() {
        let mut app = App::new();
        app.show(Show::Message, "Seen.");
        app.ask(&menu("Top"));
        app.show(Show::Exit, "");
        app.show(Show::Message, "Your changes are saved in ums-data.txt.");
        app.show(Show::Text, "\nEnd of input.\n");
        assert_eq!(app.unseen(), ["Your changes are saved in ums-data.txt."]);
    }
}
