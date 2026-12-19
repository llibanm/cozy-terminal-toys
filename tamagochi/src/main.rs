mod app;
mod pet;
mod pet_error;
mod storage;
mod ui;

use std::io;
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::DefaultTerminal;

use crate::app::{Action, App};

fn main() -> io::Result<()> {
    let name = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "Mochi".to_string());
    let mut app = App::new(name);

    let mut terminal = ratatui::init();
    let result = run(&mut terminal, &mut app);
    ratatui::restore();
    result
}

fn run(terminal: &mut DefaultTerminal, app: &mut App) -> io::Result<()> {
    let tick_rate = Duration::from_millis(250);
    let mut last_tick = Instant::now();

    while !app.should_quit {
        terminal.draw(|frame| ui::render(frame, app))?;

        let timeout = tick_rate.saturating_sub(last_tick.elapsed());
        if event::poll(timeout)?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            match key.code {
                KeyCode::Char('f' | 'F') => app.update(Action::Feed),
                KeyCode::Char('p' | 'P') => app.update(Action::Play),
                KeyCode::Char('s' | 'S') => app.update(Action::ToggleSleep),
                KeyCode::Char('q' | 'Q') | KeyCode::Esc => app.update(Action::Quit),
                _ => {}
            }
        }

        if last_tick.elapsed() >= tick_rate {
            app.update(Action::Tick);
            last_tick = Instant::now();
        }
    }

    Ok(())
}
