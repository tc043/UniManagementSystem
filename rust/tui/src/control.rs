//! Turns a question into a control: a list to pick from, a row of buttons, or
//! a field with suggestions. Whatever the control, the program gets the line
//! it would get from someone typing at the console.

use crate::field::Field;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ums::{Choice, Kind, Question};
use unicode_width::UnicodeWidthStr;

/// The room for a row of buttons in the smallest window.
const BUTTONS_WIDTH: usize = 40;

/// One thing to pick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// What the user reads.
    pub label: String,
    /// The line the program gets.
    pub answer: String,
    /// The key that picks it at once.
    pub key: Option<char>,
}

impl Item {
    fn new(label: &str, answer: &str, key: Option<char>) -> Self {
        Self {
            label: label.to_string(),
            answer: answer.to_string(),
            key,
        }
    }

    /// The columns of a button: two blanks on each side, and one between.
    fn button_width(&self) -> usize {
        self.label.width() + 5
    }
}

#[derive(Debug)]
pub struct Pick {
    pub items: Vec<Item>,
    pub at: usize,
    /// The item Esc picks.
    pub back: Option<usize>,
}

/// A line to offer below a field: the ID, and words to tell it by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    pub id: String,
    pub label: String,
    pub answer: String,
}

#[derive(Debug)]
pub struct Entry {
    pub field: Field,
    pub suggestions: Vec<Suggestion>,
    /// The highlighted one of [`Entry::matches`].
    pub at: usize,
    /// What to say in the empty field.
    pub hint: &'static str,
    /// Whether the program takes nothing but a suggestion.
    strict: bool,
}

#[derive(Debug)]
pub enum Control {
    /// One item a line.
    List(Pick),
    /// All items on one line.
    Buttons(Pick),
    Entry(Entry),
}

/// The answer a key gave: what to show for it, and the line for the program.
#[derive(Debug, PartialEq, Eq)]
pub struct Reply {
    pub shown: String,
    pub line: String,
}

impl Control {
    /// `is_top` is whether this is the program's first menu. Leaving another
    /// one goes back to the one before.
    pub fn new(question: &Question, is_top: bool) -> Self {
        let choices = &question.choices;
        match &question.kind {
            Kind::Menu { options, .. } => Self::menu(options, is_top),
            Kind::Enter => Self::Buttons(pick(&[("Continue", "")], Some(0))),
            Kind::YesNo { removes } => {
                let mut pick = pick(&[("Yes", "y"), ("No", "n")], Some(1));
                // Starts on No where Yes would take something away.
                pick.at = usize::from(*removes);
                Self::Buttons(pick)
            }
            Kind::Retry => Self::Buttons(pick(&[("Try again", "R"), ("Give up", "")], Some(1))),
            Kind::Step => {
                let mut pick = pick_choices(choices);
                for item in &mut pick.items {
                    item.key = item.answer.chars().next();
                }
                Self::List(pick)
            }
            Kind::Value if choices.is_empty() => Self::entry(question, "", false),
            Kind::Value => {
                let mut pick = pick_choices(choices);
                let is_current = |i: &Item| i.answer.eq_ignore_ascii_case(&question.current);
                if !question.current.is_empty() {
                    pick.at = pick.items.iter().position(is_current).unwrap_or(0);
                }
                let width: usize = pick.items.iter().map(Item::button_width).sum();
                if width > BUTTONS_WIDTH {
                    Self::List(pick)
                } else {
                    Self::Buttons(pick)
                }
            }
            Kind::Text => Self::entry(question, "", false),
            Kind::Number => Self::entry(question, "a number", false),
            Kind::Id if choices.is_empty() => Self::entry(question, "there is none", true),
            Kind::Id => Self::entry(question, "type to search", true),
            Kind::Ids => Self::entry(question, "", false).with_all(),
        }
    }

    fn menu(options: &[String], is_top: bool) -> Self {
        let last = options.len().saturating_sub(1);
        let mut items = Vec::new();
        for (i, option) in options.iter().enumerate() {
            let number = (i + 1).to_string();
            let label = if i == last && !is_top { "Back" } else { option };
            let key = number.chars().next().filter(|_| number.len() == 1);
            items.push(Item::new(label, &number, key));
        }
        Self::List(Pick {
            items,
            at: 0,
            back: Some(last),
        })
    }

    fn entry(question: &Question, hint: &'static str, strict: bool) -> Self {
        let suggestion = |choice: &Choice| Suggestion {
            id: choice.answer.clone(),
            label: choice.label.clone(),
            answer: choice.answer.clone(),
        };
        Self::Entry(Entry {
            field: Field::new(&question.current),
            suggestions: question.choices.iter().map(suggestion).collect(),
            at: 0,
            hint,
            strict,
        })
    }

    /// Offers all suggestions together, before each of them.
    fn with_all(mut self) -> Self {
        if let Self::Entry(Entry { suggestions, .. }) = &mut self {
            let ids: Vec<&str> = suggestions.iter().map(|s| s.id.as_str()).collect();
            let all = Suggestion {
                id: "all".to_string(),
                label: "All of these".to_string(),
                answer: ids.join(","),
            };
            if !suggestions.is_empty() {
                suggestions.insert(0, all);
            }
        }
        self
    }

    /// Whether Home and End are for a field or its suggestions, and not for a
    /// page that scrolls.
    pub fn has_ends(&self) -> bool {
        match self {
            Self::List(_) | Self::Buttons(_) => false,
            Self::Entry(entry) => !entry.field.is_empty() || !entry.suggestions.is_empty(),
        }
    }

    /// What `key` does. `None` means that it gave no answer.
    pub fn key(&mut self, key: KeyEvent) -> Option<Reply> {
        match self {
            Self::List(pick) => match key.code {
                KeyCode::Up => pick.step(-1),
                KeyCode::Down => pick.step(1),
                KeyCode::Home => pick.go(0),
                KeyCode::End => pick.go(usize::MAX),
                _ => pick.key(key),
            },
            Self::Buttons(pick) => match key.code {
                KeyCode::Left | KeyCode::BackTab => pick.step(-1),
                KeyCode::Right => pick.step(1),
                _ => pick.key(key),
            },
            Self::Entry(entry) => entry.key(key),
        }
    }
}

/// Items that are picked by the first letter of their labels.
fn pick(items: &[(&str, &str)], back: Option<usize>) -> Pick {
    let mut found: Vec<Item> = Vec::new();
    for (label, answer) in items {
        let key = label.chars().next().map(|c| c.to_ascii_lowercase());
        let is_free = found.iter().all(|item| item.key != key);
        found.push(Item::new(label, answer, key.filter(|_| is_free)));
    }
    Pick {
        items: found,
        at: 0,
        back,
    }
}

/// One item for each choice. Esc picks the one with the empty answer.
fn pick_choices(choices: &[Choice]) -> Pick {
    let items: Vec<(&str, &str)> = choices
        .iter()
        .map(|c| (c.label.as_str(), c.answer.as_str()))
        .collect();
    let back = items.iter().position(|(_, answer)| answer.is_empty());
    pick(&items, back)
}

impl Pick {
    fn step(&mut self, by: isize) -> Option<Reply> {
        let n = self.items.len().max(1);
        self.at = self.at.saturating_add(n).saturating_add_signed(by) % n;
        None
    }

    fn go(&mut self, to: usize) -> Option<Reply> {
        self.at = to.min(self.items.len().saturating_sub(1));
        None
    }

    fn reply(&self, i: usize) -> Option<Reply> {
        self.items.get(i).map(|item| Reply {
            shown: item.label.clone(),
            line: item.answer.clone(),
        })
    }

    fn key(&mut self, key: KeyEvent) -> Option<Reply> {
        match key.code {
            KeyCode::Enter => self.reply(self.at),
            KeyCode::Esc => self.back.and_then(|i| self.reply(i)),
            KeyCode::Char(c) if !with_command(key) => {
                let c = c.to_ascii_lowercase();
                let i = self.items.iter().position(|item| item.key == Some(c))?;
                self.at = i;
                self.reply(i)
            }
            _ => None,
        }
    }
}

/// Whether Ctrl or Alt is down. Both together are AltGr, which types.
fn with_command(key: KeyEvent) -> bool {
    key.modifiers.contains(KeyModifiers::CONTROL) != key.modifiers.contains(KeyModifiers::ALT)
}

impl Entry {
    /// The suggestions that fit what is typed, best first.
    pub fn matches(&self) -> Vec<&Suggestion> {
        let typed = self.field.text().trim().to_lowercase();
        if typed.is_empty() {
            return self.suggestions.iter().collect();
        }
        let mut found = Vec::new();
        for s in &self.suggestions {
            let id = s.id.to_lowercase();
            let rank = if id == typed {
                0
            } else if id.starts_with(&typed) {
                1
            } else if id.contains(&typed) || s.label.to_lowercase().contains(&typed) {
                2
            } else {
                continue;
            };
            found.push((rank, s));
        }
        found.sort_by_key(|(rank, _)| *rank);
        found.into_iter().map(|(_, s)| s).collect()
    }

    /// Whether the program is sure to refuse what is typed.
    pub fn fits_nothing(&self) -> bool {
        self.strict && !self.field.is_empty() && self.matches().is_empty()
    }

    pub fn paste(&mut self, text: &str) {
        self.field.insert(text);
        self.at = 0;
    }

    fn key(&mut self, key: KeyEvent) -> Option<Reply> {
        let last = self.matches().len().saturating_sub(1);
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Enter => return Some(self.reply()),
            KeyCode::Up => self.at = self.at.saturating_sub(1),
            KeyCode::Down => self.at = (self.at + 1).min(last),
            KeyCode::Left => self.field.left(),
            KeyCode::Right => self.field.right(),
            // With nothing typed, they are for the list.
            KeyCode::Home if self.field.is_empty() => self.at = 0,
            KeyCode::End if self.field.is_empty() => self.at = last,
            KeyCode::Home => self.field.home(),
            KeyCode::End => self.field.end(),
            KeyCode::Char(c) if with_command(key) => {
                match c {
                    'a' if control => self.field.home(),
                    'e' if control => self.field.end(),
                    'u' if control => self.field.clear(),
                    'w' if control => self.field.delete_word(),
                    _ => return None,
                }
                self.at = 0;
            }
            KeyCode::Char(c) => {
                self.field.insert(c.encode_utf8(&mut [0; 4]));
                self.at = 0;
            }
            KeyCode::Backspace => {
                self.field.backspace();
                self.at = 0;
            }
            KeyCode::Delete => {
                self.field.delete();
                self.at = 0;
            }
            KeyCode::Esc => {
                self.field.clear();
                self.at = 0;
            }
            _ => {}
        }
        None
    }

    /// The highlighted suggestion, or what is typed if nothing fits it.
    fn reply(&self) -> Reply {
        if let Some(s) = self.matches().get(self.at) {
            let shown = if s.id.chars().any(char::is_uppercase) {
                format!("{}  {}", s.id, s.label)
            } else {
                s.label.clone()
            };
            return Reply {
                shown,
                line: s.answer.clone(),
            };
        }
        let text = self.field.text();
        Reply {
            shown: text.clone(),
            line: text,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(control: &mut Control, code: KeyCode) -> Option<Reply> {
        control.key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    fn line(control: &mut Control, code: KeyCode) -> String {
        press(control, code).map_or("nothing".to_string(), |r| r.line)
    }

    fn question(kind: Kind) -> Question {
        Question::new("", "", kind)
    }

    #[test]
    fn a_menu_takes_arrows_numbers_and_esc() {
        let question = question(Kind::Menu {
            title: "Sub".to_string(),
            options: ["One", "Two", "Exit"].map(String::from).to_vec(),
        });
        let mut menu = Control::new(&question, false);
        assert_eq!(press(&mut menu, KeyCode::Down), None);
        assert_eq!(line(&mut menu, KeyCode::Enter), "2");
        assert_eq!(line(&mut menu, KeyCode::Char('1')), "1");
        assert_eq!(line(&mut menu, KeyCode::Char('4')), "nothing");
        assert_eq!(line(&mut menu, KeyCode::Up), "nothing");
        assert_eq!(line(&mut menu, KeyCode::Enter), "3");
        for (is_top, label) in [(false, "Back"), (true, "Exit")] {
            let mut menu = Control::new(&question, is_top);
            let left = press(&mut menu, KeyCode::Esc).map(|r| (r.shown, r.line));
            assert_eq!(left, Some((label.to_string(), "3".to_string())));
        }
    }

    #[test]
    fn home_and_end_go_to_the_ends() {
        let question = question(Kind::Menu {
            title: "Sub".to_string(),
            options: ["One", "Two", "Exit"].map(String::from).to_vec(),
        });
        let mut menu = Control::new(&question, false);
        assert_eq!(press(&mut menu, KeyCode::End), None);
        assert_eq!(line(&mut menu, KeyCode::Enter), "3");
        assert_eq!(press(&mut menu, KeyCode::Home), None);
        assert_eq!(line(&mut menu, KeyCode::Enter), "1");

        let ids = (1..=30_000).map(|i| Choice::new(&format!("S{i:06}"), ""));
        let mut question = Question::new("Student", "", Kind::Id);
        question.choices = ids.collect();
        let mut entry = Control::new(&question, false);
        assert!(entry.has_ends());
        press(&mut entry, KeyCode::End);
        assert_eq!(line(&mut entry, KeyCode::Enter), "S030000");
        press(&mut entry, KeyCode::Home);
        assert_eq!(line(&mut entry, KeyCode::Enter), "S000001");
        // In what is typed, they move the cursor.
        press(&mut entry, KeyCode::Char('2'));
        press(&mut entry, KeyCode::Home);
        press(&mut entry, KeyCode::Char('1'));
        press(&mut entry, KeyCode::End);
        press(&mut entry, KeyCode::Char('3'));
        assert_eq!(line(&mut entry, KeyCode::Enter), "S000123");
    }

    #[test]
    fn yes_and_no() {
        let sure = |removes| Control::new(&question(Kind::YesNo { removes }), false);
        let mut c = sure(false);
        assert_eq!(line(&mut c, KeyCode::Enter), "y");
        assert_eq!(line(&mut c, KeyCode::Char('n')), "n");
        assert_eq!(line(&mut c, KeyCode::Esc), "n");
        let mut c = sure(true);
        assert_eq!(line(&mut c, KeyCode::Enter), "n");
        assert_eq!(line(&mut c, KeyCode::Char('Y')), "y");
        let mut c = Control::new(&question(Kind::Retry), false);
        assert_eq!(line(&mut c, KeyCode::Char('g')), "");
        assert_eq!(line(&mut c, KeyCode::Char('t')), "R");
    }

    #[test]
    fn a_current_value_is_filled_in() {
        let mut c = Control::new(&question(Kind::Text).current("MATHS (I)"), false);
        assert_eq!(line(&mut c, KeyCode::Enter), "MATHS (I)");
        let types = question(Kind::Value)
            .or("Main", "Main")
            .or("Elective", "Elective")
            .current("ELECTIVE");
        let mut c = Control::new(&types, false);
        assert_eq!(line(&mut c, KeyCode::Enter), "Elective");
        assert_eq!(line(&mut c, KeyCode::Char('m')), "Main");
    }

    #[test]
    fn values_are_buttons_while_there_is_room() {
        let mut levels = question(Kind::Value);
        assert!(matches!(Control::new(&levels, false), Control::Entry(_)));
        for level in ["DEGREE", "DOCTORATE", "MASTER"] {
            levels = levels.or(level, level);
            assert!(matches!(Control::new(&levels, false), Control::Buttons(_)));
        }
        let Control::List(pick) = Control::new(&levels.or("DIPLOMA", "DIPLOMA"), false) else {
            panic!("no list");
        };
        // Only the first D has a key.
        let keys: Vec<Option<char>> = pick.items.iter().map(|i| i.key).collect();
        assert_eq!(keys, [Some('d'), None, Some('m'), None]);
    }

    #[test]
    fn a_step_goes_by_its_numbers() {
        let step = question(Kind::Step).or("1", "All").or("", "Back");
        let mut c = Control::new(&step, false);
        assert_eq!(line(&mut c, KeyCode::Char('a')), "nothing");
        assert_eq!(line(&mut c, KeyCode::Char('1')), "1");
        assert_eq!(line(&mut c, KeyCode::Esc), "");
    }

    #[test]
    fn suggestions_give_way_to_what_is_typed() {
        let materials = question(Kind::Id)
            .or("done", "Finish")
            .or("1", "Lecture Notes")
            .or("2", "Lecture Slides");
        let mut c = Control::new(&materials, false);
        assert_eq!(line(&mut c, KeyCode::Enter), "done");
        press(&mut c, KeyCode::Down);
        press(&mut c, KeyCode::Down);
        assert_eq!(line(&mut c, KeyCode::Enter), "2");
        press(&mut c, KeyCode::Char('n'));
        press(&mut c, KeyCode::Char('o'));
        assert_eq!(line(&mut c, KeyCode::Enter), "1");
        press(&mut c, KeyCode::Char('9'));
        assert!(matches!(&c, Control::Entry(e) if e.fits_nothing()));
        assert_eq!(line(&mut c, KeyCode::Enter), "no9");
        press(&mut c, KeyCode::Esc);
        assert_eq!(line(&mut c, KeyCode::Enter), "done");
    }

    #[test]
    fn several_can_be_given_at_once() {
        let mut none = Control::new(&question(Kind::Ids), false);
        assert_eq!(line(&mut none, KeyCode::Enter), "");
        let codes = question(Kind::Ids).or("AB1", "one").or("AB2", "two");
        let mut c = Control::new(&codes, false);
        assert_eq!(line(&mut c, KeyCode::Enter), "AB1,AB2");
        press(&mut c, KeyCode::Down);
        assert_eq!(line(&mut c, KeyCode::Enter), "AB1");
        for key in "AB2,AB1".chars() {
            press(&mut c, KeyCode::Char(key));
        }
        assert_eq!(line(&mut c, KeyCode::Enter), "AB2,AB1");
    }
}
