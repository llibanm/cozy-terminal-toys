use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph},
};

use crate::app::App;
use crate::pet::Mood;

pub fn render(frame: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(6),
            Constraint::Length(9),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(frame.area());

    render_header(frame, app, chunks[0]);
    render_sprite(frame, app, chunks[1]);
    render_stats(frame, app, chunks[2]);
    render_status(frame, app, chunks[3]);
    render_footer(frame, chunks[4]);
}

fn render_header(frame: &mut Frame, app: &App, area: Rect) {
    let mood = app.pet.mood();
    let (mood_label, mood_color) = mood_badge(mood);

    let line = Line::from(vec![
        Span::styled(
            app.pet.name.as_str(),
            Style::default().add_modifier(Modifier::BOLD),
        ),
        Span::raw("  |  Mood: "),
        Span::styled(
            mood_label,
            Style::default().fg(mood_color).add_modifier(Modifier::BOLD),
        ),
    ]);

    let header = Paragraph::new(line)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL).title("Tamagochi"));

    frame.render_widget(header, area);
}

fn render_sprite(frame: &mut Frame, app: &App, area: Rect) {
    let mood = app.pet.mood();
    let (_, mood_color) = mood_badge(mood);
    let sprite = sprite_for_mood(mood, app.pet.tick);

    let lines: Vec<Line<'static>> = sprite.iter().map(|&row| Line::from(row)).collect();
    let widget = Paragraph::new(lines)
        .alignment(Alignment::Center)
        .style(Style::default().fg(mood_color))
        .block(Block::default().borders(Borders::ALL).title("Pet"));

    frame.render_widget(widget, area);
}

fn render_stats(frame: &mut Frame, app: &App, area: Rect) {
    let stat_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
        ])
        .split(area);

    let hunger_color = stat_color(app.pet.hunger, app.pet.is_hungry());
    let happiness_color = stat_color(app.pet.happiness, !app.pet.is_happy());
    let energy_color = stat_color(app.pet.energy, app.pet.is_tired());

    render_gauge(
        frame,
        "Hunger",
        app.pet.hunger,
        hunger_color,
        stat_chunks[0],
    );
    render_gauge(
        frame,
        "Happiness",
        app.pet.happiness,
        happiness_color,
        stat_chunks[1],
    );
    render_gauge(
        frame,
        "Energy",
        app.pet.energy,
        energy_color,
        stat_chunks[2],
    );
}

fn render_gauge(frame: &mut Frame, label: &str, value: u8, color: Color, area: Rect) {
    let clamped = u16::from(value.min(100));
    let gauge = Gauge::default()
        .block(Block::default().borders(Borders::ALL).title(label))
        .gauge_style(Style::default().fg(color))
        .percent(clamped)
        .label(format!("{clamped}%"));

    frame.render_widget(gauge, area);
}

fn render_status(frame: &mut Frame, app: &App, area: Rect) {
    let widget = match app.errors.last() {
        Some(err) => Paragraph::new(err.to_string())
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
        None => Paragraph::new("").alignment(Alignment::Center),
    };

    frame.render_widget(widget, area);
}

fn render_footer(frame: &mut Frame, area: Rect) {
    let footer = Paragraph::new("[f] Feed  [p] Play  [s] Sleep  [q] Quit")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::DarkGray));

    frame.render_widget(footer, area);
}

fn stat_color(value: u8, is_critical: bool) -> Color {
    if is_critical {
        Color::Red
    } else if value <= 60 {
        Color::Yellow
    } else {
        Color::Green
    }
}

fn mood_badge(mood: Mood) -> (&'static str, Color) {
    match mood {
        Mood::Happy => ("(^_^) Happy", Color::Green),
        Mood::Hungry => ("(o_o) Hungry", Color::Yellow),
        Mood::Tired => ("(-_-) Tired", Color::Yellow),
        Mood::Sleeping => ("(u_u) Sleeping", Color::Cyan),
        Mood::Sad => ("(T_T) Sad", Color::Red),
    }
}

fn sprite_for_mood(mood: Mood, tick: u64) -> &'static [&'static str] {
    let frame_a = tick.is_multiple_of(2);
    match (mood, frame_a) {
        (Mood::Happy, true) => &[
            "  /\\_/\\  ",
            " ( ^.^ ) ",
            "  > ~ <  ",
            " /     \\ ",
        ],
        (Mood::Happy, false) => &[
            "  /\\_/\\  ",
            " ( ^-^ ) ",
            " \\> ~ </ ",
            "  /   \\  ",
        ],
        (Mood::Hungry, true) => &[
            "  /\\_/\\  ",
            " ( o.o ) ",
            "  ( ~ )  ",
            "  /| |\\  ",
        ],
        (Mood::Hungry, false) => &[
            "  /\\_/\\  ",
            " ( O.O ) ",
            "  ( o )  ",
            "  /| |\\  ",
        ],
        (Mood::Tired, true) => &[
            "  /\\_/\\  ",
            " ( -.- ) ",
            "  ( _ )  ",
            "  /   \\  ",
        ],
        (Mood::Tired, false) => &[
            "  /\\_/\\  ",
            " ( -_- ) ",
            "  ( o )  ",
            "  /   \\  ",
        ],
        (Mood::Sleeping, true) => &[
            "  /\\_/\\   z ",
            " ( u.u ) Z  ",
            "  ( _ )     ",
            "  /___\\     ",
        ],
        (Mood::Sleeping, false) => &[
            "  /\\_/\\  Z  ",
            " ( u.u )   z",
            "  ( _ )     ",
            "  /___\\     ",
        ],
        (Mood::Sad, true) => &[
            "  /\\_/\\  ",
            " ( T.T ) ",
            "  ( ^ )  ",
            "  /   \\  ",
        ],
        (Mood::Sad, false) => &[
            "  /\\_/\\  ",
            " ( ;.; ) ",
            "  ( ~ )  ",
            "  /   \\  ",
        ],
    }
}
