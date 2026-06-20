use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::history::History;
use crate::timer::{RunState, Timer, TimerConfig};

pub struct App {
    pub timer: Timer,
    pub history: History,
    pub should_quit: bool,
    pub last_tick: Instant,
    pub show_help: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            timer: Timer::new(TimerConfig::default()),
            history: History::load(),
            should_quit: false,
            last_tick: Instant::now(),
            show_help: false,
        }
    }

    /// Called on every Event::Tick. Advances the countdown by real elapsed
    /// time (not just a fixed step), so drift from slow renders doesn't
    /// accumulate.
    pub fn on_tick(&mut self) {
        let now = Instant::now();
        let delta = now - self.last_tick;
        self.last_tick = now;

        if let Some(finished_phase) = self.timer.tick(delta) {
            let duration_secs = finished_phase.duration(&self.timer.config).as_secs();
            self.history.push(finished_phase, duration_secs);
            self.timer.advance_phase();
        }
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.should_quit = true;
            }
            KeyCode::Char(' ') | KeyCode::Enter => self.timer.toggle_pause(),
            KeyCode::Char('r') => self.timer.reset_phase(),
            KeyCode::Char('s') => self.skip_phase(),
            KeyCode::Char('?') | KeyCode::Char('h') => self.show_help = !self.show_help,
            _ => {}
        }
    }

    /// Manually skip to the next phase without waiting for the countdown,
    /// without logging it as a completed session.
    fn skip_phase(&mut self) {
        self.timer.advance_phase();
    }
}

pub const TICK_RATE: Duration = Duration::from_millis(250);