//! What the program showed since its last question, as lines for the page.

use ums::Show;

/// One line to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    Text(String),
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

#[derive(Debug, Default)]
pub struct Shown {
    /// The screens that ended.
    ended: Vec<Vec<Line>>,
    /// The screen that is open, and its last line, if that is open too.
    screen: Vec<Line>,
    line: String,
}

impl Shown {
    pub fn add(&mut self, what: Show, text: &str) {
        if what != Show::Text {
            self.end_line();
        }
        match what {
            Show::Screen => {
                let screen = std::mem::take(&mut self.screen);
                self.ended.push(screen);
            }
            Show::Title | Show::Heading => {
                self.screen.push(Line::Heading(text.trim().to_string()));
            }
            Show::Message => self.screen.push(Line::Message(text.trim().to_string())),
            // The next menu says it too.
            Show::Exit => {}
            Show::Text => {
                for part in text.split_inclusive('\n') {
                    self.line.push_str(part);
                    if part.ends_with('\n') {
                        let line = std::mem::take(&mut self.line);
                        self.screen.push(text_line(&line));
                    }
                }
            }
        }
    }

    fn end_line(&mut self) {
        if !self.line.is_empty() {
            let line = std::mem::take(&mut self.line);
            self.screen.push(text_line(&line));
        }
    }

    /// Takes all lines out, and says whether a new screen began.
    pub fn take(&mut self) -> (bool, Vec<Line>) {
        self.end_line();
        let mut screens = std::mem::take(&mut self.ended);
        let new_screen = !screens.is_empty();
        screens.push(std::mem::take(&mut self.screen));
        let mut lines = Vec::new();
        for screen in screens {
            let screen = tidy(screen);
            if !screen.is_empty() && !lines.is_empty() {
                lines.push(Line::Break);
            }
            lines.extend(screen);
        }
        (new_screen, lines)
    }
}

fn text_line(line: &str) -> Line {
    Line::Text(line.replace('\t', "    ").trim_end().to_string())
}

fn is_blank(line: &Line) -> bool {
    matches!(line, Line::Text(t) if t.is_empty())
}

/// Drops the blank lines around a screen, and repeated ones inside it.
fn tidy(lines: Vec<Line>) -> Vec<Line> {
    let mut kept: Vec<Line> = Vec::new();
    for line in lines {
        if !is_blank(&line) || kept.last().is_some_and(|last| !is_blank(last)) {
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
    fn text_comes_in_pieces() {
        let mut shown = Shown::default();
        for piece in ["\n\nT001", "   ", "A, B\n", "\n\nC\tD\n\n", "open"] {
            shown.add(Show::Text, piece);
        }
        shown.add(Show::Message, " Done.\n");
        let mut lines = ["T001   A, B", "", "C    D", "", "open"].map(text).to_vec();
        lines.push(Line::Message("Done.".to_string()));
        assert_eq!(shown.take(), (false, lines));
        assert_eq!(shown.take(), (false, Vec::new()));
    }

    #[test]
    fn a_result_and_a_new_screen() {
        let mut shown = Shown::default();
        shown.add(Show::Exit, "");
        shown.add(Show::Screen, "");
        shown.add(Show::Heading, "Result");
        shown.add(Show::Text, "| A |\n\n");
        shown.add(Show::Screen, "");
        shown.add(Show::Screen, "");
        shown.add(Show::Title, "Next");
        let lines = vec![
            Line::Heading("Result".to_string()),
            text("| A |"),
            Line::Break,
            Line::Heading("Next".to_string()),
        ];
        assert_eq!(shown.take(), (true, lines));
    }
}
