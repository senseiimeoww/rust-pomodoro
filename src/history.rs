use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::timer::Phase;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    pub phase: String,
    /// unix timestamp (seconds) when the session finished
    pub finished_at: i64,
    pub duration_secs: u64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct History {
    pub records: Vec<SessionRecord>,
}

impl History {
    pub fn load() -> Self {
        let path = match data_file_path() {
            Some(p) => p,
            None => return History::default(),
        };
        match fs::read_to_string(&path) {
            Ok(s) => serde_json::from_str(&s).unwrap_or_default(),
            Err(_) => History::default(),
        }
    }

    pub fn save(&self) {
        let Some(path) = data_file_path() else { return };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    pub fn push(&mut self, phase: Phase, duration_secs: u64) {
        let finished_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        self.records.push(SessionRecord {
            phase: phase.label().to_string(),
            finished_at,
            duration_secs,
        });
        self.save();
    }

    /// Total focused (work) minutes across all recorded sessions.
    pub fn total_focus_minutes(&self) -> u64 {
        self.records
            .iter()
            .filter(|r| r.phase == Phase::Work.label())
            .map(|r| r.duration_secs / 60)
            .sum()
    }

    pub fn completed_work_count(&self) -> usize {
        self.records
            .iter()
            .filter(|r| r.phase == Phase::Work.label())
            .count()
    }
}

fn data_file_path() -> Option<PathBuf> {
    let dirs = directories::ProjectDirs::from("dev", "pomodoro-tui", "pomodoro-tui")?;
    Some(dirs.data_dir().join("history.json"))
}