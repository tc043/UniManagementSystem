//! The original `utility` package: `UI` helpers and `Menu`.

use crate::java::text::{left, trim, upper};
use crate::java::{print, println, Scanner};

/// `UI.title(title)`.
pub fn title(title: &str) {
    println(&format!(":: {title} ::\n"));
}

/// `UI.nextSlide()`.
pub fn next_slide() {
    println(&format!("\n\n{}\n\n", "-".repeat(118)));
}

/// `UI.exit()`.
pub fn exit() {
    message("Exit...\n");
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
    println(s);
    print("Please confirm your action. Proceed? (Y/Else): ");
    let mut scanner = Scanner::new();
    let confirm = upper(&trim(&scanner.next_line()));
    if confirm == "Y" {
        message("Action Confirmed.\n");
        true
    } else {
        false
    }
}

/// `UI.message(s)`.
pub fn message(s: &str) {
    print(&format!("\u{1b}[34mMessage: {s}\u{1b}[0m"));
}

/// `UI.pressToCont()`.
pub fn press_to_cont() {
    message("Press any key to continue...");
    let mut scanner = Scanner::new();
    scanner.next_line();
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

    /// `displayAndGetChoice()`.
    pub fn display_and_get_choice(&self) -> i32 {
        let mut scanner = Scanner::new();
        let n = i32::try_from(self.options.len()).unwrap_or(i32::MAX);
        loop {
            next_slide();
            title(&self.title);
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
            for i in 0..left_lines.len().max(right_lines.len()) {
                let l = left_lines.get(i).map_or("", String::as_str);
                let r = right_lines.get(i).map_or("", String::as_str);
                print(&format!("{}{r}\n", left(l, 50)));
            }
            print("\nEnter your option: ");
            if scanner.has_next_int() {
                let choice = scanner.next_int();
                if (1..=n).contains(&choice) {
                    return choice;
                }
                message(&format!(
                    "Invalid option, please enter a number between 1 and {n}."
                ));
            } else {
                message("Invalid input, please enter a number.");
                scanner.next();
            }
        }
    }
}
