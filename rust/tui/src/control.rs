//! Turns what the program asks into a control: a list to pick from, a row of
//! buttons, or a field with suggestions. Whatever the control, the program
//! gets the line it would get from someone typing at the console.

use crate::field::Field;
use crate::output::{Asks, Line};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ums::{Record, Records};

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
    /// Offered only once something is typed: the page lists what the program
    /// will take, and this is not on it.
    pub hidden: bool,
}

impl Suggestion {
    fn new(id: &str, label: &str) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
            answer: id.to_string(),
            hidden: false,
        }
    }
}

#[derive(Debug)]
pub struct Entry {
    pub field: Field,
    pub suggestions: Vec<Suggestion>,
    /// The highlighted one of [`Entry::matches`].
    pub at: usize,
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

/// What the control can look at besides the question.
pub struct Context<'a> {
    pub records: Option<&'a Records>,
    /// What is on the page.
    pub page: &'a [Line],
    /// The title of the last menu, and what was picked there.
    pub menu: &'a str,
    pub action: &'a str,
}

impl Control {
    /// `Asks::Again` is not for here: it keeps the control there is.
    pub fn new(asks: &Asks, context: &Context) -> Self {
        match asks {
            Asks::Menu { title, options } => Self::menu(title, options),
            Asks::Options { options, .. } => Self::options(options),
            Asks::Line { question } => Self::question(question, context),
            Asks::Continue | Asks::Again => Self::Buttons(pick(&[("Continue", "", 'c')], Some(0))),
        }
    }

    fn menu(title: &str, options: &[String]) -> Self {
        let last = options.len().saturating_sub(1);
        let mut items = Vec::new();
        for (i, option) in options.iter().enumerate() {
            let number = (i + 1).to_string();
            let is_exit = i == last && option == "Exit";
            let label = if is_exit && title != TOP_MENU {
                "Back"
            } else {
                option
            };
            let key = number.chars().next().filter(|_| number.len() == 1);
            items.push(Item::new(label, &number, key));
        }
        Self::List(Pick {
            items,
            at: 0,
            back: Some(last),
        })
    }

    fn options(options: &[(String, String)]) -> Self {
        let mut items = Vec::new();
        let mut back = None;
        for (key, label) in options {
            if key == "Else" {
                back = Some(items.len());
                items.push(Item::new("Back", "", None));
            } else {
                items.push(Item::new(label, key, key.chars().next()));
            }
        }
        Self::List(Pick { items, at: 0, back })
    }

    fn question(question: &str, context: &Context) -> Self {
        let q = question.to_lowercase();
        let current = current_value(question, context.page);
        if q.contains("(y/else)") {
            return Self::Buttons(yes_no(&q, "Y", "N"));
        }
        if q.contains("(yes/no)") {
            return Self::Buttons(yes_no(&q, "yes", "no"));
        }
        if q.contains("'r' to retry") {
            return Self::Buttons(pick(
                &[("Try again", "R", 't'), ("Give up", "Q", 'g')],
                Some(1),
            ));
        }
        if q.contains("gender") {
            return Self::Buttons(pick(&[("Male", "M", 'm'), ("Female", "F", 'f')], None));
        }
        if q.contains("tutor type") {
            return Self::Buttons(pick(
                &[
                    ("Lecture", "Lecture", 'l'),
                    ("Tutorial", "Tutorial", 't'),
                    ("Practical", "Practical", 'p'),
                ],
                None,
            ));
        }
        if q.contains("course type") {
            let mut types = pick(
                &[
                    ("Main", "Main", 'm'),
                    ("Elective", "Elective", 'e'),
                    ("Repeat", "Repeat", 'r'),
                ],
                None,
            );
            if let Some(i) = types
                .items
                .iter()
                .position(|i| i.label.eq_ignore_ascii_case(&current))
            {
                types.at = i;
            }
            return Self::Buttons(types);
        }
        if q.contains("payment status") {
            return Self::Buttons(pick(
                &[
                    ("Paid", "1", 'p'),
                    ("Unpaid", "2", 'u'),
                    ("Either", "", 'e'),
                ],
                Some(2),
            ));
        }
        if q.contains("education background") {
            let levels = context.records.map(Records::education_levels);
            let items: Vec<Item> = levels
                .unwrap_or_default()
                .iter()
                .map(|level| Item::new(level, level, None))
                .collect();
            if !items.is_empty() {
                return Self::Buttons(Pick {
                    items,
                    at: 0,
                    back: None,
                });
            }
        }
        Self::Entry(Entry {
            field: Field::new(&current),
            suggestions: suggestions(&q, context),
            at: 0,
        })
    }

    /// What `key` does. `None` means that it gave no answer.
    pub fn key(&mut self, key: KeyEvent) -> Option<Reply> {
        match self {
            Self::List(pick) => match key.code {
                KeyCode::Up => pick.step(-1),
                KeyCode::Down => pick.step(1),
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

pub const TOP_MENU: &str = "University Management System";

fn pick(items: &[(&str, &str, char)], back: Option<usize>) -> Pick {
    Pick {
        items: items
            .iter()
            .map(|(label, answer, key)| Item::new(label, answer, Some(*key)))
            .collect(),
        at: 0,
        back,
    }
}

/// Starts on No where Yes would take something away.
fn yes_no(question: &str, yes: &str, no: &str) -> Pick {
    let mut pick = pick(&[("Yes", yes, 'y'), ("No", no, 'n')], Some(1));
    if question.contains("remov") {
        pick.at = 1;
    }
    pick
}

/// The value a question offers to change: `(current: X)`, or the
/// `Original Name: X` above it.
fn current_value(question: &str, page: &[Line]) -> String {
    let lower = question.to_ascii_lowercase();
    if let Some(at) = lower.find("current: ") {
        let value = &question[at + "current: ".len()..];
        let value = value.trim_end_matches([':', ' ']);
        return value.strip_suffix(')').unwrap_or(value).to_string();
    }
    let label = if lower.contains("new name for student") {
        "Original Name: "
    } else if lower.contains("new email for student") {
        "Original Email: "
    } else {
        return String::new();
    };
    page.iter()
        .find_map(|line| match line {
            Line::Text(t) => t.strip_prefix(label).map(str::to_string),
            _ => None,
        })
        .unwrap_or_default()
}

/// What to offer for a question, given in lower case. The program decides
/// what is right; this only saves typing.
fn suggestions(q: &str, context: &Context) -> Vec<Suggestion> {
    let mut found = Vec::new();
    if q.contains("0 to finish") {
        found.push(Suggestion::new("0", "Finish"));
    }
    if q.contains("'done' to finish") || q.contains("material to add") {
        found.push(Suggestion::new("done", "Finish"));
    }
    if q.contains("or 0/-") {
        let label = if q.contains("minimum") {
            "No minimum"
        } else {
            "No maximum"
        };
        found.push(Suggestion::new("0", label));
    }
    if q.contains("number of the material") {
        found.extend(numbered(context.page));
    } else if let Some(records) = context.records {
        let mut records: Vec<Suggestion> = known(q, context, records)
            .iter()
            .map(|r| Suggestion::new(&r.id, &r.label))
            .collect();
        if q.contains("separated by commas") && !records.is_empty() {
            let all: Vec<&str> = records.iter().map(|r| r.id.as_str()).collect();
            let answer = all.join(",");
            found.push(Suggestion {
                id: "all".to_string(),
                label: "Every course".to_string(),
                answer,
                hidden: false,
            });
        }
        let listed: Vec<bool> = records
            .iter()
            .map(|r| on_page(&r.id, context.page))
            .collect();
        if listed.contains(&true) {
            for (record, listed) in records.iter_mut().zip(listed) {
                record.hidden = !listed;
            }
        }
        found.extend(records);
    }
    if q.contains("0 to remove all") {
        found.push(Suggestion::new("0", "Remove all of them"));
    }
    if q.contains("'cancel' to exit") {
        found.push(Suggestion::new("cancel", "Remove nothing"));
    }
    found
}

/// The records whose ID a question wants. None if it wants a new one.
fn known(q: &str, context: &Context, records: &Records) -> Vec<Record> {
    let wants = |names: &[&str]| names.iter().any(|name| q.contains(name));
    if wants(&["format:", "enter new "]) {
        Vec::new()
    } else if wants(&["student id"]) {
        if context.menu.ends_with("Blacklist") && context.action.starts_with("Remove") {
            records.blacklisted()
        } else {
            records.students()
        }
    } else if wants(&["programme id", "program id", "programme code"]) {
        records.programmes()
    } else if wants(&["course code", "course id"]) {
        records.courses()
    } else if wants(&["group id", "group no"]) {
        records.groups()
    } else if wants(&["tutor id"]) {
        records.tutors()
    } else if wants(&["tutor name"]) {
        let tutors = records.tutors().into_iter();
        tutors
            .map(|t| Record {
                id: t.label,
                label: t.id,
            })
            .collect()
    } else {
        Vec::new()
    }
}

/// The `1. Something` lines of the page.
pub fn numbered(page: &[Line]) -> Vec<Suggestion> {
    let mut found = Vec::new();
    for line in page {
        let Line::Text(text) = line else { continue };
        let Some((number, label)) = text.split_once(". ") else {
            continue;
        };
        if number.parse::<u32>().is_ok() && !label.starts_with(' ') {
            found.push(Suggestion::new(number, label));
        }
    }
    found
}

fn on_page(id: &str, page: &[Line]) -> bool {
    page.iter().any(|line| match line {
        Line::Text(t) => t
            .split(|c: char| !c.is_alphanumeric())
            .any(|word| word == id),
        _ => false,
    })
}

impl Pick {
    fn step(&mut self, by: isize) -> Option<Reply> {
        let n = self.items.len().max(1);
        self.at = self.at.saturating_add(n).saturating_add_signed(by) % n;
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
            return self.suggestions.iter().filter(|s| !s.hidden).collect();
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
            found.push(((rank, s.hidden), s));
        }
        found.sort_by_key(|(rank, _)| *rank);
        found.into_iter().map(|(_, s)| s).collect()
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

    fn ask(question: &str, page: &[Line]) -> Control {
        let asks = Asks::Line {
            question: question.to_string(),
        };
        let context = Context {
            records: None,
            page,
            menu: "",
            action: "",
        };
        Control::new(&asks, &context)
    }

    fn line(control: &mut Control, code: KeyCode) -> String {
        press(control, code).map_or("nothing".to_string(), |r| r.line)
    }

    #[test]
    fn a_menu_takes_arrows_numbers_and_esc() {
        let options = ["One", "Two", "Exit"].map(String::from);
        let mut menu = Control::menu("Sub", &options);
        assert_eq!(press(&mut menu, KeyCode::Down), None);
        assert_eq!(line(&mut menu, KeyCode::Enter), "2");
        assert_eq!(line(&mut menu, KeyCode::Char('1')), "1");
        assert_eq!(line(&mut menu, KeyCode::Char('4')), "nothing");
        assert_eq!(line(&mut menu, KeyCode::Up), "nothing");
        assert_eq!(line(&mut menu, KeyCode::Enter), "3");
        let back = press(&mut menu, KeyCode::Esc);
        assert_eq!(
            back.map(|r| (r.shown, r.line)),
            Some(("Back".into(), "3".into()))
        );
    }

    #[test]
    fn yes_and_no() {
        let mut c = ask("Approve registrant? (Y/Else):", &[]);
        assert_eq!(line(&mut c, KeyCode::Enter), "Y");
        assert_eq!(line(&mut c, KeyCode::Char('n')), "N");
        assert_eq!(line(&mut c, KeyCode::Esc), "N");
        let mut c = ask(
            "Are you sure you want to remove this programme? (Yes/No)",
            &[],
        );
        assert_eq!(line(&mut c, KeyCode::Enter), "no");
        assert_eq!(line(&mut c, KeyCode::Char('Y')), "yes");
    }

    #[test]
    fn a_current_value_is_filled_in() {
        let mut c = ask("Enter new course name (current: MATHS (I)):", &[]);
        assert_eq!(line(&mut c, KeyCode::Enter), "MATHS (I)");
        let mut c = ask("Enter new Programme ID (Format: XXX, Current: RDS):", &[]);
        assert_eq!(line(&mut c, KeyCode::Enter), "RDS");
        let mut c = ask("Enter new course type (current: ELECTIVE):", &[]);
        assert_eq!(line(&mut c, KeyCode::Enter), "Elective");
        let page = [Line::Text("Original Email: a@b.com".to_string())];
        let mut c = ask("Enter new email for student:", &page);
        assert_eq!(line(&mut c, KeyCode::Enter), "a@b.com");
    }

    #[test]
    fn suggestions_give_way_to_what_is_typed() {
        let page = ["1. Lecture Notes", "2. Lecture Slides", "1.   A table"];
        let page = page.map(|t| Line::Text(t.to_string()));
        let mut c = ask("Enter the number of the material to add:", &page);
        assert_eq!(line(&mut c, KeyCode::Enter), "done");
        press(&mut c, KeyCode::Down);
        press(&mut c, KeyCode::Down);
        assert_eq!(line(&mut c, KeyCode::Enter), "2");
        press(&mut c, KeyCode::Char('n'));
        press(&mut c, KeyCode::Char('o'));
        assert_eq!(line(&mut c, KeyCode::Enter), "1");
        press(&mut c, KeyCode::Char('9'));
        assert_eq!(line(&mut c, KeyCode::Enter), "no9");
        press(&mut c, KeyCode::Esc);
        assert_eq!(line(&mut c, KeyCode::Enter), "done");
    }

    #[test]
    fn what_the_page_does_not_list_waits_to_be_typed() {
        let suggest = |id: &str, hidden| Suggestion {
            hidden,
            ..Suggestion::new(id, "a course")
        };
        let mut c = Control::Entry(Entry {
            field: Field::default(),
            suggestions: vec![suggest("AB1", true), suggest("AB2", false)],
            at: 0,
        });
        assert_eq!(line(&mut c, KeyCode::Enter), "AB2");
        press(&mut c, KeyCode::Char('a'));
        assert_eq!(line(&mut c, KeyCode::Enter), "AB2");
        press(&mut c, KeyCode::Down);
        assert_eq!(line(&mut c, KeyCode::Enter), "AB1");
    }
}
