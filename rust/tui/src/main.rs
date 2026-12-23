//! A full-screen terminal interface for the University Management System.
//!
//! The program itself is the Rust port, `ums`, unchanged. This stands in for
//! its console: it shows what the program prints, and answers its questions
//! with what the user picks or types. See `rust/tui/README.md`.

mod app;
mod control;
mod field;
mod output;
#[cfg(test)]
mod replay;
mod view;

use app::{App, Step};
use ratatui::crossterm::event::{self, DisableBracketedPaste, EnableBracketedPaste};
use ratatui::crossterm::execute;
use ratatui::DefaultTerminal;
use std::io::{stdin, stdout, IsTerminal};
use std::process::ExitCode;
use ums::{FrontEnd, Records};

struct Screen {
    terminal: DefaultTerminal,
    app: App,
}

impl FrontEnd for Screen {
    fn start(&mut self, records: Records) {
        self.app.records = Some(records);
    }

    fn print(&mut self, text: &str) {
        self.app.print(text);
    }

    /// Runs the interface until the user answers. Leaving, or losing the
    /// terminal, is the end of the input.
    fn read_line(&mut self) -> Option<String> {
        self.app.ask();
        loop {
            self.terminal
                .draw(|frame| view::draw(frame, &mut self.app))
                .ok()?;
            match self.app.event(&event::read().ok()?) {
                Step::Stay => {}
                Step::Answer(line) => return Some(line),
                Step::Quit => return None,
            }
        }
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let _ = execute!(stdout(), DisableBracketedPaste);
        ratatui::restore();
    }
}

fn main() -> ExitCode {
    if !stdin().is_terminal() || !stdout().is_terminal() {
        eprintln!("This needs a terminal. For piped input, use the console program in rust/app.");
        return ExitCode::FAILURE;
    }
    let terminal = match ratatui::try_init() {
        Ok(terminal) => terminal,
        Err(e) => {
            ratatui::restore();
            eprintln!("Could not set up the terminal: {e}");
            return ExitCode::FAILURE;
        }
    };
    let _ = execute!(stdout(), EnableBracketedPaste);
    ums::run_with(Box::new(Screen {
        terminal,
        app: App::new(),
    }));
    ExitCode::SUCCESS
}
