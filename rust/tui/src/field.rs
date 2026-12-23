//! One line of text being typed.

use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

#[derive(Debug, Default)]
pub struct Field {
    /// The characters as a reader sees them, so that an accent or an emoji
    /// made of several code points moves and deletes as one.
    chars: Vec<String>,
    cursor: usize,
}

/// Whether the program would take `c` for the end of the line, or a terminal
/// for a command.
fn unwanted(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')
}

impl Field {
    pub fn new(text: &str) -> Self {
        let mut field = Self::default();
        field.insert(text);
        field
    }

    pub fn text(&self) -> String {
        self.chars.concat()
    }

    pub fn is_empty(&self) -> bool {
        self.chars.is_empty()
    }

    /// Types `text` at the cursor. A line break or a tab in it becomes a
    /// space, and other control characters are dropped.
    pub fn insert(&mut self, text: &str) {
        let text: String = text
            .replace("\r\n", " ")
            .chars()
            .map(|c| {
                if matches!(c, '\n' | '\r' | '\t') {
                    ' '
                } else {
                    c
                }
            })
            .filter(|&c| !unwanted(c))
            .collect();
        let before = self.chars[..self.cursor].concat() + &text;
        let after = self.chars[self.cursor..].concat();
        self.cursor = before.graphemes(true).count();
        self.chars = (before + &after)
            .graphemes(true)
            .map(str::to_string)
            .collect();
        self.cursor = self.cursor.min(self.chars.len());
    }

    pub fn clear(&mut self) {
        self.chars.clear();
        self.cursor = 0;
    }

    pub fn backspace(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            self.chars.remove(self.cursor);
        }
    }

    pub fn delete(&mut self) {
        if self.cursor < self.chars.len() {
            self.chars.remove(self.cursor);
        }
    }

    /// Deletes back to the start of the word before the cursor.
    pub fn delete_word(&mut self) {
        let blank = |c: &String| c.trim().is_empty();
        while self.cursor > 0 && blank(&self.chars[self.cursor - 1]) {
            self.backspace();
        }
        while self.cursor > 0 && !blank(&self.chars[self.cursor - 1]) {
            self.backspace();
        }
    }

    pub fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn right(&mut self) {
        self.cursor = (self.cursor + 1).min(self.chars.len());
    }

    pub fn home(&mut self) {
        self.cursor = 0;
    }

    pub fn end(&mut self) {
        self.cursor = self.chars.len();
    }

    /// The part to show in `width` columns, and the cursor's column in it.
    pub fn view(&self, width: usize) -> (String, usize) {
        let mut start = 0;
        let columns = |from: usize| self.chars[from..self.cursor].concat().width();
        while start < self.cursor && columns(start) >= width {
            start += 1;
        }
        let mut shown = String::new();
        for c in &self.chars[start..] {
            if shown.width() + c.width() > width {
                break;
            }
            shown.push_str(c);
        }
        (shown, columns(start))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_and_deleting() {
        let mut f = Field::new("alice tan");
        f.delete_word();
        assert_eq!(f.text(), "alice ");
        f.insert("lim");
        f.home();
        f.delete();
        f.right();
        f.insert("X");
        assert_eq!(f.text(), "lXice lim");
        f.end();
        f.backspace();
        assert_eq!(f.text(), "lXice li");
        f.clear();
        f.backspace();
        f.delete();
        f.left();
        assert!(f.is_empty());
    }

    #[test]
    fn a_paste_stays_one_line() {
        let f = Field::new("a\r\nb\nc\td\u{1b}[31m\u{85}e\u{2028}f");
        assert_eq!(f.text(), "a b c d[31mef");
    }

    #[test]
    fn joined_characters_move_as_one() {
        let mut f = Field::new("a👩‍🎓e\u{301}");
        f.backspace();
        assert_eq!(f.text(), "a👩‍🎓");
        f.backspace();
        assert_eq!(f.text(), "a");
    }

    #[test]
    fn a_long_line_scrolls_with_the_cursor() {
        let mut f = Field::new("0123456789");
        assert_eq!(f.view(5), ("6789".to_string(), 4));
        f.home();
        assert_eq!(f.view(5), ("01234".to_string(), 0));
        let wide = Field::new("学生管理");
        assert_eq!(wide.view(5), ("管理".to_string(), 4));
        assert_eq!(wide.view(0), (String::new(), 0));
    }
}
