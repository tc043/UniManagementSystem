//! Draws the interface. Colours are the terminal's own sixteen, so they
//! follow its theme.

use crate::app::App;
use crate::control::{Control, Entry, Pick};
use crate::page::Line as Shown;
use ratatui::layout::{Constraint, Layout, Margin, Position, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Clear, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState,
};
use ratatui::Frame;
use ums::Saving;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

const ACCENT: Color = Color::Cyan;
const DIM: Style = Style::new().fg(Color::DarkGray);
pub const PICKED: Style = Style::new().fg(Color::Black).bg(ACCENT);
const MIN_WIDTH: u16 = 44;
const MIN_HEIGHT: u16 = 12;
/// Room for the tables that come up often, with a frame.
const TABLE_WIDTH: usize = 80;

pub fn draw(frame: &mut Frame, app: &mut App) {
    let area = frame.area();
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        let note = format!("Please make this window at least {MIN_WIDTH} by {MIN_HEIGHT}.");
        frame.render_widget(Paragraph::new(wrap(&note, area.width).join("\n")), area);
        return;
    }
    let [top, body, bottom] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(area);
    header(frame, app, top);
    if app.zoomed {
        page(frame, app, body);
    } else if app.page.is_empty() {
        let width = ask_width(app).min(body.width);
        let [left, right] =
            Layout::horizontal([Constraint::Length(width), Constraint::Fill(1)]).areas(body);
        ask(frame, app, left);
        if app.is_menu() {
            glance(frame, app, right);
        }
    } else {
        let menu_width = ask_width(app);
        if app.is_menu() && usize::from(body.width) >= usize::from(menu_width) + TABLE_WIDTH {
            let [left, right] =
                Layout::horizontal([Constraint::Length(menu_width), Constraint::Fill(1)])
                    .areas(body);
            ask(frame, app, left);
            page(frame, app, right);
        } else {
            // The question follows the text, and stays in sight if it is long.
            let lines = page_lines(&app.page, body.width.saturating_sub(4)).len() + 2;
            let height = ask_height(app, body.width).min(body.height.saturating_sub(4));
            let [upper, lower, _] = Layout::vertical([
                Constraint::Max(u16::try_from(lines).unwrap_or(u16::MAX)),
                Constraint::Length(height),
                Constraint::Fill(0),
            ])
            .areas(body);
            page(frame, app, upper);
            ask(frame, app, lower);
        }
    }
    footer(frame, app, bottom);
    if app.quitting {
        quit(frame, app, area);
    }
}

fn header(frame: &mut Frame, app: &App, area: Rect) {
    let mut trail: Vec<&str> = app.menu.split(" | ").map(str::trim).collect();
    if !app.action.is_empty() {
        trail.push(&app.action);
    }
    // The start of a long trail matters least.
    let mut text = trail.join(" › ");
    while trail.len() > 1 && text.width() + 2 > usize::from(area.width) {
        trail.remove(0);
        text = format!("… › {}", trail.join(" › "));
    }
    let style = Style::new().fg(Color::White).bg(Color::Blue).bold();
    frame.render_widget(Paragraph::new(format!(" {text}")).style(style), area);
}

/// The keys that do something now, and what. `ends` also names Home and End.
fn footer_keys(app: &App, ends: bool) -> Vec<(&'static str, &'static str)> {
    let pages = if ends {
        "PgUp PgDn Home End"
    } else {
        "PgUp PgDn"
    };
    let mut keys = vec![("Ctrl+C", "quit")];
    if app.quitting {
        return vec![("Enter", "quit"), ("Esc", "stay")];
    }
    if app.zoomed {
        keys.extend([("Tab", "close"), ("↑↓ ←→", "scroll"), (pages, "page")]);
        return keys;
    }
    match &app.control {
        Control::List(pick) => {
            keys.extend([("↑↓", "move"), ("Enter", "choose")]);
            if pick.back.is_some() && !app.is_top() {
                keys.push(("Esc", "back"));
            }
        }
        Control::Buttons(pick) if pick.items.len() == 1 => keys.push(("Enter", "continue")),
        Control::Buttons(_) => keys.extend([("←→", "move"), ("Enter", "choose")]),
        Control::Entry(entry) => {
            let matches = entry.matches().len();
            if ends && entry.field.is_empty() && matches > max_suggestions(app) {
                keys.push(("↑↓ Home End", "pick"));
            } else if matches > 0 {
                keys.push(("↑↓", "pick"));
            }
            keys.push(("Enter", "accept"));
            if !entry.field.is_empty() {
                keys.push(("Esc", "clear"));
            }
        }
    }
    if !app.page.is_empty() {
        if app.scrolls() {
            let has_ends = app.control.has_ends();
            keys.push((if has_ends { "PgUp PgDn" } else { pages }, "scroll"));
        }
        keys.push(("Tab", "full view"));
    }
    keys
}

fn footer(frame: &mut Frame, app: &App, area: Rect) {
    let width = |(key, does): &(&str, &str)| key.width() + does.width() + 4;
    let room = usize::from(area.width);
    // Home and End are named only if that leaves no other key out.
    let mut keys = footer_keys(app, true);
    if keys.iter().map(width).sum::<usize>() > room {
        keys = footer_keys(app, false);
    }
    let mut spans = Vec::new();
    let mut used = 0;
    // Quitting is listed first so that it is never the one left out.
    for key in keys {
        used += width(&key);
        if used > room {
            break;
        }
        let (key, does) = key;
        spans.extend([
            Span::styled(format!(" {key} "), Style::new().bold()),
            Span::styled(format!("{does}  "), DIM),
        ]);
    }
    frame.render_widget(Line::from(spans), area);
}

fn frame_block(title: &str, colour: Color) -> Block<'static> {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(colour));
    if title.is_empty() {
        block
    } else {
        block.title(Span::styled(
            format!(" {title} "),
            Style::new().fg(colour).bold(),
        ))
    }
}

// ----------------------------------------------------------------- the page

fn page(frame: &mut Frame, app: &mut App, area: Rect) {
    let lines = page_lines(&app.page, area.width.saturating_sub(4));
    let height = u16::try_from(lines.len() + 2).unwrap_or(u16::MAX);
    let area = Rect {
        height: area.height.min(height),
        ..area
    };
    let inner = area.inner(Margin::new(2, 1));
    let widest = lines.iter().map(Line::width).max().unwrap_or(0);
    let scroll = &mut app.scroll;
    scroll.height = usize::from(inner.height);
    scroll.max_down = lines.len().saturating_sub(scroll.height);
    scroll.max_right = widest.saturating_sub(usize::from(inner.width));
    scroll.down = scroll.down.min(scroll.max_down);
    scroll.right = scroll.right.min(scroll.max_right);

    let mut block = frame_block("", Color::DarkGray);
    if scroll.max_down > 0 {
        let last = scroll.down + scroll.height;
        let note = format!(" {}-{last} of {} ", scroll.down + 1, lines.len());
        block = block.title_bottom(Line::styled(note, DIM).right_aligned());
    }
    if scroll.max_right > 0 {
        let note = if app.zoomed {
            " ←→ for the rest "
        } else {
            " cut off, Tab for all "
        };
        block = block.title_bottom(Line::styled(note, DIM));
    }
    frame.render_widget(block, area);
    let (total, down, right) = (scroll.max_down, scroll.down, scroll.right);
    let shown: Vec<Line> = lines
        .into_iter()
        .skip(down)
        .take(usize::from(inner.height))
        .collect();
    let right = u16::try_from(right).unwrap_or(u16::MAX);
    frame.render_widget(Paragraph::new(shown).scroll((0, right)), inner);
    if total > 0 {
        let mut state = ScrollbarState::new(total + 1).position(down);
        let bar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
            .begin_symbol(None)
            .end_symbol(None)
            .style(DIM);
        frame.render_stateful_widget(bar, area.inner(Margin::new(0, 1)), &mut state);
    }
}

/// Whether a line only draws: `=====`, `|-----|` and the like.
fn is_rule(text: &str) -> bool {
    let text = text.trim();
    text.len() >= 5 && text.chars().all(|c| "=-|\\/+_ ".contains(c))
}

fn page_lines(page: &[Shown], width: u16) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    for (i, line) in page.iter().enumerate() {
        match line {
            Shown::Text(text) if is_rule(text) => lines.push(Line::styled(text.clone(), DIM)),
            Shown::Text(text) => {
                let rule = |j: Option<usize>| {
                    let line = j.and_then(|j| page.get(j));
                    matches!(line, Some(Shown::Text(t)) if is_rule(t))
                };
                let is_table_head = rule(i.checked_sub(1)) && rule(Some(i + 1));
                if is_table_head {
                    lines.push(Line::styled(text.clone(), Style::new().bold()));
                } else {
                    lines.push(Line::raw(text.clone()));
                }
            }
            Shown::Heading(text) => {
                lines.push(Line::styled(text.clone(), Style::new().fg(ACCENT).bold()));
            }
            Shown::Message(text) => message(text, width, &mut lines),
            Shown::Answer { question, answer } => lines.push(Line::from(vec![
                Span::styled(format!("{question}  "), DIM),
                Span::styled(answer.clone(), Style::new().fg(ACCENT)),
            ])),
            Shown::Break => lines.push(Line::raw("")),
        }
    }
    lines
}

/// A message in the colour of its news. That is a guess from its words, and
/// only the look depends on it.
fn message(text: &str, width: u16, lines: &mut Vec<Line<'static>>) {
    const BAD: [&str; 11] = [
        "invalid",
        "not ",
        "cannot",
        "must",
        "fail",
        "already",
        "please",
        "no ",
        "cancel",
        "duplicate",
        "only",
    ];
    const GOOD: [&str; 8] = [
        "success",
        "confirmed",
        "approved",
        "added",
        "removed",
        "updated",
        "created",
        "is open",
    ];
    let lower = text.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| lower.contains(w));
    let (mark, colour) = if has(&BAD) {
        ("! ", Color::Yellow)
    } else if has(&GOOD) {
        ("✓ ", Color::Green)
    } else {
        ("• ", ACCENT)
    };
    let style = Style::new().fg(colour);
    for (i, part) in wrap(text, width.saturating_sub(2)).into_iter().enumerate() {
        let mark = if i == 0 { mark } else { "  " };
        lines.push(Line::styled(format!("{mark}{part}"), style));
    }
}

/// Breaks text at spaces to fit `width`, and inside a word only if the word
/// is wider than that.
fn wrap(text: &str, width: u16) -> Vec<String> {
    let width = usize::from(width.max(1));
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            if !line.is_empty() && line.width() + 1 + word.width() > width {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            for c in word.graphemes(true) {
                if !line.is_empty() && line.width() + c.width() > width {
                    lines.push(std::mem::take(&mut line));
                }
                line.push_str(c);
            }
        }
        lines.push(line);
    }
    lines
}

// -------------------------------------------------------------- the control

/// How many suggestions to show: fewer when there is a page to read too.
fn max_suggestions(app: &App) -> usize {
    if app.page.is_empty() {
        14
    } else {
        8
    }
}

fn ask_width(app: &App) -> u16 {
    let widest = match &app.control {
        Control::List(pick) => pick.items.iter().map(|i| i.label.width() + 9).max(),
        _ => None,
    };
    let width = if app.is_menu() {
        widest.unwrap_or(0).max(title(app).width() + 6).max(40)
    } else {
        TABLE_WIDTH
    };
    u16::try_from(width).unwrap_or(u16::MAX)
}

/// The last part of the menu's title.
fn title(app: &App) -> &str {
    if app.is_menu() {
        app.menu.rsplit(" | ").next().unwrap_or_default().trim()
    } else {
        ""
    }
}

fn ask_height(app: &App, width: u16) -> u16 {
    let question = wrap(&app.question, width.saturating_sub(4)).len();
    let control = match &app.control {
        Control::List(pick) => pick.items.len(),
        Control::Buttons(_) => 1,
        Control::Entry(entry) if entry.fits_nothing() => 2,
        Control::Entry(entry) => 1 + entry.matches().len().min(max_suggestions(app)),
    };
    u16::try_from(question + control + 2).unwrap_or(u16::MAX)
}

fn ask(frame: &mut Frame, app: &App, area: Rect) {
    let height = ask_height(app, area.width).min(area.height);
    let area = Rect { height, ..area };
    let mut block = frame_block(title(app), ACCENT);
    if let Control::Entry(entry) = &app.control {
        let matches = entry.matches().len();
        if matches > max_suggestions(app) {
            let note = format!(" {} of {matches} ", entry.at + 1);
            block = block.title_bottom(Line::styled(note, DIM).right_aligned());
        }
    }
    frame.render_widget(block, area);
    let inner = area.inner(Margin::new(2, 1));
    let question = wrap(&app.question, inner.width);
    // What Enter would give matters more than the end of a long question.
    let needed = match &app.control {
        Control::Entry(entry) if !entry.matches().is_empty() => 2,
        _ => 1,
    };
    let rows = question
        .len()
        .min(usize::from(inner.height.saturating_sub(needed)));
    let [upper, lower] = Layout::vertical([
        Constraint::Length(u16::try_from(rows).unwrap_or(0)),
        Constraint::Fill(1),
    ])
    .areas(inner);
    let question: Vec<Line> = question.into_iter().map(|l| Line::from(l).bold()).collect();
    frame.render_widget(Paragraph::new(question), upper);
    match &app.control {
        Control::List(pick) => list(frame, pick, lower),
        Control::Buttons(pick) => buttons(frame, pick, lower),
        Control::Entry(entry) => field(frame, app, entry, lower),
    }
}

/// The first of `n` rows to show in `height` so that row `at` is one of them.
fn first_row(at: usize, height: usize) -> usize {
    (at + 1).saturating_sub(height)
}

fn row(text: &str, width: u16, picked: bool) -> Line<'static> {
    let width = usize::from(width);
    let mut shown = String::new();
    for c in text.graphemes(true) {
        if shown.width() + c.width() > width {
            break;
        }
        shown.push_str(c);
    }
    let pad = width.saturating_sub(shown.width());
    let line = Line::raw(shown + &" ".repeat(pad));
    if picked {
        line.style(PICKED.add_modifier(Modifier::BOLD))
    } else {
        line
    }
}

fn list(frame: &mut Frame, pick: &Pick, area: Rect) {
    let height = usize::from(area.height);
    let rows: Vec<Line> = pick
        .items
        .iter()
        .enumerate()
        .skip(first_row(pick.at, height))
        .take(height)
        .map(|(i, item)| {
            let key = item.key.unwrap_or(' ');
            let text = format!(" {key}  {}", item.label);
            row(&text, area.width, i == pick.at)
        })
        .collect();
    frame.render_widget(Paragraph::new(rows), area);
}

fn buttons(frame: &mut Frame, pick: &Pick, area: Rect) {
    let mut spans = Vec::new();
    for (i, item) in pick.items.iter().enumerate() {
        let style = if i == pick.at {
            PICKED.add_modifier(Modifier::BOLD)
        } else {
            Style::new().fg(ACCENT)
        };
        spans.push(Span::styled(format!("  {}  ", item.label), style));
        spans.push(Span::raw(" "));
    }
    frame.render_widget(Line::from(spans), area);
}

fn field(frame: &mut Frame, app: &App, entry: &Entry, area: Rect) {
    let [input, below] = Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(area);
    let width = input.width.saturating_sub(3);
    let (text, cursor) = entry.field.view(usize::from(width));
    let text = if entry.field.is_empty() {
        Span::styled(entry.hint, DIM)
    } else {
        Span::raw(text)
    };
    let mark = Span::styled("› ", Style::new().fg(ACCENT).bold());
    frame.render_widget(Line::from(vec![mark, text]), input);
    if !app.quitting {
        let x = input.x + 2 + u16::try_from(cursor).unwrap_or(0).min(width);
        frame.set_cursor_position(Position::new(x, input.y));
    }

    if entry.fits_nothing() {
        frame.render_widget(Line::styled("  nothing here fits", DIM), below);
        return;
    }
    let matches = entry.matches();
    let height = usize::from(below.height);
    let ids = matches.iter().map(|s| s.id.width()).max().unwrap_or(0);
    let rows: Vec<Line> = matches
        .iter()
        .enumerate()
        .skip(first_row(entry.at, height))
        .take(height)
        .map(|(i, s)| {
            let pad = " ".repeat(ids - s.id.width());
            let text = format!("  {}{pad}  {}", s.id, s.label);
            row(&text, below.width, i == entry.at)
        })
        .collect();
    frame.render_widget(Paragraph::new(rows), below);
}

/// What the program holds, beside a menu that has nothing else to show.
fn glance(frame: &mut Frame, app: &App, area: Rect) {
    let Some(records) = &app.records else { return };
    let width = 28;
    if area.width < width {
        return;
    }
    let area = Rect {
        width,
        height: area.height.min(8),
        ..area
    };
    frame.render_widget(frame_block("At a glance", Color::DarkGray), area);
    let rows: Vec<Line> = records
        .counts()
        .iter()
        .map(|(name, n)| {
            Line::from(vec![
                Span::styled(format!("{name:<18}"), DIM),
                Span::styled(format!("{n:>6}"), Style::new().bold()),
            ])
        })
        .collect();
    frame.render_widget(Paragraph::new(rows), area.inner(Margin::new(2, 1)));
}

fn quit(frame: &mut Frame, app: &App, area: Rect) {
    let lost: &[&str] = match (app.saving, app.is_menu()) {
        (Saving::Off, _) => &["Nothing is saved: changes will be lost."],
        (Saving::Fails, _) => &["Saving failed: changes will be lost."],
        (Saving::Works, true) => &["Changes are saved at each menu."],
        (Saving::Works, false) => &[
            "Changes are saved at each menu.",
            "What you did since the last one is lost.",
        ],
    };
    let height = u16::try_from(lost.len() + 4).unwrap_or(u16::MAX);
    let area = area.centered(Constraint::Length(44), Constraint::Length(height));
    frame.render_widget(Clear, area);
    frame.render_widget(frame_block("Quit?", Color::Yellow), area);
    let mut text: Vec<Line> = lost.iter().map(|line| Line::raw(*line)).collect();
    text.push(Line::raw(""));
    text.push(Line::from(vec![
        Span::styled("Enter", Style::new().bold()),
        Span::styled(" quit    ", DIM),
        Span::styled("Esc", Style::new().bold()),
        Span::styled(" stay", DIM),
    ]));
    frame.render_widget(Paragraph::new(text), area.inner(Margin::new(2, 1)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Step;
    use ratatui::backend::TestBackend;
    use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    use ratatui::Terminal;
    use ums::{Kind, Question, Show};

    fn screen(app: &mut App, width: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, 24)).unwrap();
        terminal.draw(|frame| draw(frame, app)).unwrap();
        let cells = terminal.backend().buffer().content();
        cells.iter().map(|cell| cell.symbol()).collect()
    }

    fn press(app: &mut App, code: KeyCode) {
        let key = KeyEvent::new(code, KeyModifiers::NONE);
        assert_eq!(app.event(&Event::Key(key)), Step::Stay);
    }

    #[test]
    fn home_and_end_go_to_the_ends_of_a_long_text() {
        let mut app = App::new();
        for i in 1..=30_000 {
            app.show(Show::Text, &format!("Student {i}\n"));
        }
        app.ask(&Question::new("", "", Kind::Enter));
        assert!(screen(&mut app, 80).contains("PgUp PgDn Home End"));
        assert!(!screen(&mut app, 60).contains("Home"));
        // Beside the question, and then filling the screen.
        for zoomed in [false, true] {
            assert_eq!(app.zoomed, zoomed);
            press(&mut app, KeyCode::Home);
            assert!(screen(&mut app, 80).contains(" Student 1 "));
            press(&mut app, KeyCode::End);
            assert!(screen(&mut app, 80).contains(" Student 30000 "));
            press(&mut app, KeyCode::PageUp);
            assert!(!screen(&mut app, 80).contains(" Student 30000 "));
            press(&mut app, KeyCode::Tab);
        }
    }

    #[test]
    fn wrapping_keeps_every_character() {
        assert_eq!(wrap("one two three", 7), ["one two", "three"]);
        assert_eq!(wrap("abcdefgh ij", 3), ["abc", "def", "gh", "ij"]);
        assert_eq!(wrap("学生管理", 5), ["学生", "管理"]);
        assert_eq!(wrap("", 5), Vec::<String>::new());
    }

    #[test]
    fn rules_are_told_from_text() {
        assert!(is_rule("|=====\\"));
        assert!(is_rule(" ------"));
        assert!(!is_rule("- RDS"));
        assert!(!is_rule("|  |"));
    }
}
