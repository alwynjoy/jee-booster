use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, Result};

/// Every selection/attempt mode. Revision deliberately sits outside fresh
/// coverage, while practice has its own ledger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Mini,
    Chapter,
    Custom,
    RankBooster,
    Revision,
    Practice,
}

impl Mode {
    pub const ALL: [Mode; 6] = [
        Mode::Mini,
        Mode::Chapter,
        Mode::Custom,
        Mode::RankBooster,
        Mode::Revision,
        Mode::Practice,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Mini => "mini",
            Mode::Chapter => "chapter",
            Mode::Custom => "custom",
            Mode::RankBooster => "rank_booster",
            Mode::Revision => "revision",
            Mode::Practice => "practice",
        }
    }

    /// Revision is the only mode that must never touch fresh-test coverage.
    pub fn writes_coverage(self) -> bool {
        !matches!(self, Mode::Revision)
    }

    pub fn uses_reservations(self) -> bool {
        matches!(
            self,
            Mode::Mini | Mode::Chapter | Mode::Custom | Mode::RankBooster
        )
    }
}

impl fmt::Display for Mode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for Mode {
    type Err = CoreError;

    fn from_str(value: &str) -> Result<Self> {
        match value {
            "mini" => Ok(Mode::Mini),
            "chapter" => Ok(Mode::Chapter),
            "custom" => Ok(Mode::Custom),
            "rank_booster" => Ok(Mode::RankBooster),
            "revision" => Ok(Mode::Revision),
            "practice" => Ok(Mode::Practice),
            other => Err(CoreError::InvalidData(format!("unknown mode: {other}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestionType {
    Mcq,
    Numerical,
    Msq,
}

impl QuestionType {
    pub const ALL: [QuestionType; 3] = [
        QuestionType::Mcq,
        QuestionType::Numerical,
        QuestionType::Msq,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            QuestionType::Mcq => "mcq",
            QuestionType::Numerical => "numerical",
            QuestionType::Msq => "msq",
        }
    }

    /// Stable ordering for diagnostics and test plans.
    pub fn sort_order(self) -> u8 {
        match self {
            QuestionType::Mcq => 0,
            QuestionType::Numerical => 1,
            QuestionType::Msq => 2,
        }
    }
}

impl fmt::Display for QuestionType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for QuestionType {
    type Err = CoreError;

    fn from_str(value: &str) -> Result<Self> {
        match value {
            "mcq" => Ok(QuestionType::Mcq),
            "numerical" => Ok(QuestionType::Numerical),
            "msq" => Ok(QuestionType::Msq),
            other => Err(CoreError::InvalidData(format!(
                "unknown question type: {other}"
            ))),
        }
    }
}
