//! The learner's saved progress: one JSON file in the data directory.

use crate::content::Challenge;
use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum StageState {
    #[default]
    Locked,
    Active,
    Passed,
    /// The learner gave up on the stage and asked to see the answer.
    Revealed,
}

impl StageState {
    pub fn is_done(self) -> bool {
        matches!(self, StageState::Passed | StageState::Revealed)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StageProgress {
    pub state: StageState,
    #[serde(default)]
    pub hints_revealed: usize,
    #[serde(default)]
    pub finished_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TutorMessage {
    pub role: String,
    pub kind: String,
    pub text: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChallengeProgress {
    pub started_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub stages: BTreeMap<String, StageProgress>,
    #[serde(default)]
    pub elapsed_seconds: u64,
    /// Claude Code session id for the tutor conversation, once one exists.
    #[serde(default)]
    pub tutor_session: Option<String>,
    #[serde(default)]
    pub tutor_messages: Vec<TutorMessage>,
}

impl ChallengeProgress {
    pub fn started(&self) -> bool {
        self.started_at.is_some()
    }

    pub fn stage_state(&self, id: &str) -> StageState {
        self.stages.get(id).map(|s| s.state).unwrap_or_default()
    }

    /// The first stage that is not finished, if the challenge is started.
    pub fn active_stage<'a>(&self, challenge: &'a Challenge) -> Option<&'a str> {
        challenge
            .stages
            .iter()
            .find(|s| self.stage_state(&s.id) == StageState::Active)
            .map(|s| s.id.as_str())
    }

    pub fn stages_done(&self, challenge: &Challenge) -> usize {
        challenge
            .stages
            .iter()
            .filter(|s| self.stage_state(&s.id).is_done())
            .count()
    }

    /// "new" | "started" | "passed" | "mastered"
    pub fn status(&self, challenge: &Challenge) -> &'static str {
        if !self.started() {
            return "new";
        }
        let done = self.stages_done(challenge);
        if done == challenge.stages.len() && done > 0 {
            "mastered"
        } else if done > 0 {
            "passed"
        } else {
            "started"
        }
    }

    /// Mark a stage finished and make the next one active. Returns the id of the newly unlocked stage.
    pub fn finish_stage(
        &mut self,
        challenge: &Challenge,
        stage: &str,
        state: StageState,
    ) -> Option<String> {
        let entry = self.stages.entry(stage.to_string()).or_default();
        entry.state = state;
        entry.finished_at = Some(Utc::now());
        let idx = challenge.stage_index(stage)?;
        let next = challenge.stages.get(idx + 1)?;
        let next_entry = self.stages.entry(next.id.clone()).or_default();
        if next_entry.state == StageState::Locked {
            next_entry.state = StageState::Active;
            return Some(next.id.clone());
        }
        None
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct ProgressFile {
    #[serde(default)]
    challenges: BTreeMap<String, ChallengeProgress>,
}

#[derive(Debug)]
pub struct ProgressStore {
    path: PathBuf,
    data: ProgressFile,
}

impl ProgressStore {
    pub fn open(path: &Path) -> Result<ProgressStore> {
        let data = match std::fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
            Err(_) => ProgressFile::default(),
        };
        Ok(ProgressStore {
            path: path.to_path_buf(),
            data,
        })
    }

    pub fn get(&self, id: &str) -> ChallengeProgress {
        self.data.challenges.get(id).cloned().unwrap_or_default()
    }

    /// Change one challenge's progress and save.
    pub fn update<T>(&mut self, id: &str, f: impl FnOnce(&mut ChallengeProgress) -> T) -> T {
        let out = f(self.data.challenges.entry(id.to_string()).or_default());
        if let Err(e) = self.save() {
            eprintln!("warning: could not save progress: {e:#}");
        }
        out
    }

    pub fn remove(&mut self, id: &str) {
        self.data.challenges.remove(id);
        let _ = self.save();
    }

    fn save(&self) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(&self.data)?)?;
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }
}
