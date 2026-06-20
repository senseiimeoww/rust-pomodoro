use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, List, ListItem, Paragraph},
    Frame,
};
use tui_big_text::{BigText, PixelSize};

use crate::app::App;
use crate::timer::{Phase, RunState};

pub fn draw(frame: &mut Frame, app: &App) {
    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // header / phase title
            Constraint::Min(10),   // body: countdown + history
            Constraint::Length(3), // footer / keybinds
        ])
        .split(frame.area());

    draw_header(frame, app, root[0]);

    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(root[1]);

    draw_countdown(frame, app, body[0]);
    draw_history(frame, app, body[1]);

    draw_footer(frame, app, root[2]);
}

fn phase_color(phase: Phase) -> Color {
    match phase {
        Phase::Work => Color::Red,
        Phase::ShortBreak => Color::Green,
        Phase::LongBreak => Color::Cyan,
    }
}

fn draw_header(frame: &mut Frame, app: &App, area: Rect) {
    let color = phase_color(app.timer.phase);
    let state_label = match app.timer.state {
        RunState::Running => "RUNNING",
        RunState::Paused => "PAUSED",
    };

    let title = Line::from(vec![
        Span::styled(
            format!(" {} ", app.timer.phase.label()),
            Style::default()
                .fg(Color::Black)
                .bg(color)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        Span::styled(
            state_label,
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ),
        Span::raw(format!(
            "   session #{}",
            app.timer.completed_work_sessions + 1
        )),
    ]);

    let block = Block::default().borders(Borders::ALL).title(" pomodoro-tui ");
    let para = Paragraph::new(title).block(block).alignment(Alignment::Left);
    frame.render_widget(para, area);
}

fn draw_countdown(frame: &mut Frame, app: &App, area: Rect) {
    let color = phase_color(app.timer.phase);
    let block = Block::default().borders(Borders::ALL).title(" timer ");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(8),    // big digits
            Constraint::Length(1), // spacer
            Constraint::Length(3), // gauge
        ])
        .split(inner);

    let big_text = BigText::builder()
        .pixel_size(PixelSize::Full)
        .style(Style::default().fg(color))
        .lines(vec![Line::from(app.timer.mm_ss())])
        .alignment(Alignment::Center)
        .build();
    frame.render_widget(big_text, centered_for_big_text(layout[0]));

    let ratio = app.timer.progress().clamp(0.0, 1.0);
    let gauge = Gauge::default()
        .block(Block::default())
        .gauge_style(Style::default().fg(color).bg(Color::DarkGray))
        .ratio(ratio)
        .label(format!("{:.0}%", ratio * 100.0));
    frame.render_widget(gauge, layout[2]);
}

fn draw_history(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default().borders(Borders::ALL).title(" history ");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Min(3)])
        .split(inner);

    let summary = Paragraph::new(vec![Line::from(format!(
        "Focus sessions: {}   Total focus time: {}m",
        app.history.completed_work_count(),
        app.history.total_focus_minutes()
    ))]);
    frame.render_widget(summary, layout[0]);

    let items: Vec<ListItem> = app
        .history
        .records
        .iter()
        .rev()
        .take(50)
        .map(|r| {
            let color = match r.phase.as_str() {
                "FOCUS" => Color::Red,
                "SHORT BREAK" => Color::Green,
                _ => Color::Cyan,
            };
            let time = format_timestamp(r.finished_at);
            ListItem::new(Line::from(vec![
                Span::styled(format!("{:<12}", r.phase), Style::default().fg(color)),
                Span::raw(format!(" {:>3}m  ", r.duration_secs / 60)),
                Span::styled(time, Style::default().fg(Color::DarkGray)),
            ]))
        })
        .collect();

    let list = List::new(items);
    frame.render_widget(list, layout[1]);
}

fn draw_footer(frame: &mut Frame, app: &App, area: Rect) {
    let text = if app.show_help {
        "space/enter: pause-resume   r: reset phase   s: skip phase   q: quit"
    } else {
        "press ? for help   space: pause/resume   q: quit"
    };
    let para = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL))
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(para, area);
}

/// `BigText` renders left-aligned within whatever area you give it, with
/// each glyph a fixed 8 cols wide / 8 rows tall at `PixelSize::Full`. This
/// centers a 5-character "MM:SS" string (40 cols x 8 rows) inside `area`.
fn centered_for_big_text(area: Rect) -> Rect {
    const GLYPH_W: u16 = 8;
    const GLYPH_H: u16 = 8;
    const CHARS: u16 = 5; // "MM:SS"

    let text_w = GLYPH_W * CHARS;
    let text_h = GLYPH_H;

    let w = text_w.min(area.width);
    let h = text_h.min(area.height);

    let x = area.x + (area.width.saturating_sub(w)) / 2;
    let y = area.y + (area.height.saturating_sub(h)) / 2;

    Rect::new(x, y, w, h)
}

fn format_timestamp(unix_secs: i64) -> String {
    // Lightweight HH:MM formatting without pulling in chrono.
    let secs_in_day = unix_secs.rem_euclid(86_400);
    let hh = secs_in_day / 3600;
    let mm = (secs_in_day % 3600) / 60;
    format!("{:02}:{:02}", hh, mm)
}