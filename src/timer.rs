use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Work,
    ShortBreak,
    LongBreak,
}

impl Phase {
    pub fn label(&self) -> &'static str {
        match self {
            Phase::Work => "FOCUS",
            Phase::ShortBreak => "SHORT BREAK",
            Phase::LongBreak => "LONG BREAK",
        }
    }

    pub fn duration(&self, cfg: &TimerConfig) -> Duration {
        match self {
            Phase::Work => cfg.work,
            Phase::ShortBreak => cfg.short_break,
            Phase::LongBreak => cfg.long_break,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TimerConfig {
    pub work: Duration,
    pub short_break: Duration,
    pub long_break: Duration,
    /// number of work sessions before a long break
    pub sessions_until_long_break: u32,
}

impl Default for TimerConfig {
    fn default() -> Self {
        Self {
            work: Duration::from_secs(25 * 60),
            short_break: Duration::from_secs(5 * 60),
            long_break: Duration::from_secs(15 * 60),
            sessions_until_long_break: 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunState {
    Running,
    Paused,
}

pub struct Timer {
    pub phase: Phase,
    pub remaining: Duration,
    pub state: RunState,
    pub config: TimerConfig,
    pub completed_work_sessions: u32,
}

impl Timer {
    pub fn new(config: TimerConfig) -> Self {
        Self {
            phase: Phase::Work,
            remaining: config.work,
            state: RunState::Paused,
            config,
            completed_work_sessions: 0,
        }
    }

    pub fn toggle_pause(&mut self) {
        self.state = match self.state {
            RunState::Running => RunState::Paused,
            RunState::Paused => RunState::Running,
        };
    }

    pub fn reset_phase(&mut self) {
        self.remaining = self.phase.duration(&self.config);
        self.state = RunState::Paused;
    }

    /// Advance the clock by `delta`. Returns Some(finished_phase) if the
    /// countdown hit zero this tick, signalling the caller to log history
    /// and transition to the next phase.
    pub fn tick(&mut self, delta: Duration) -> Option<Phase> {
        if self.state != RunState::Running {
            return None;
        }

        if delta >= self.remaining {
            let finished = self.phase;
            self.remaining = Duration::ZERO;
            Some(finished)
        } else {
            self.remaining -= delta;
            None
        }
    }

    /// Move to whatever phase comes after the one that just finished.
    pub fn advance_phase(&mut self) {
        if self.phase == Phase::Work {
            self.completed_work_sessions += 1;
            self.phase = if self.completed_work_sessions % self.config.sessions_until_long_break == 0
            {
                Phase::LongBreak
            } else {
                Phase::ShortBreak
            };
        } else {
            self.phase = Phase::Work;
        }
        self.remaining = self.phase.duration(&self.config);
        // auto-pause between phases so the user consciously starts the next one
        self.state = RunState::Paused;
    }

    pub fn progress(&self) -> f64 {
        let total = self.phase.duration(&self.config).as_secs_f64();
        if total <= 0.0 {
            return 0.0;
        }
        1.0 - (self.remaining.as_secs_f64() / total)
    }

    pub fn mm_ss(&self) -> String {
        let secs = self.remaining.as_secs();
        format!("{:02}:{:02}", secs / 60, secs % 60)
    }
}