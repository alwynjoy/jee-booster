use std::collections::HashMap;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::error::{CoreError, Result};
use crate::mode::Mode;
use crate::scope::{Eligibility, Scope, eligible_questions};
use crate::selection::{
    ChapterAllocation, ChapterDistribution, SelectedQuestion, SelectionPlan, SelectionRequest,
    SelectionWarning, TypeDistribution, TypeMix, allocate_capped, select,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubjectSelection {
    pub subject_id: String,
    #[serde(default)]
    pub chapters: Vec<String>,
    /// Relative subject allocation before chapter weights.
    #[serde(default = "default_weight")]
    pub weight: f64,
    #[serde(default)]
    pub allocation: ChapterAllocation,
    #[serde(default)]
    pub type_mix: Option<TypeMix>,
}

fn default_weight() -> f64 {
    1.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MultiSelectionRequest {
    pub mode: Mode,
    pub subjects: Vec<SubjectSelection>,
    pub count: usize,
    #[serde(default)]
    pub eligibility: Option<Eligibility>,
    #[serde(default)]
    pub seed: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubjectSelectionPlan {
    pub subject_id: String,
    pub requested: usize,
    pub selected_count: usize,
    pub eligible: usize,
    pub candidate_pool: usize,
    pub min_cycle: i64,
    pub chapters: Vec<ChapterDistribution>,
    pub types: Vec<TypeDistribution>,
    pub warnings: Vec<SelectionWarning>,
    pub questions: Vec<SelectedQuestion>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MultiSelectionPlan {
    pub mode: Mode,
    pub requested: usize,
    pub selected_count: usize,
    pub subjects: Vec<SubjectSelectionPlan>,
    pub warnings: Vec<SelectionWarning>,
    pub questions: Vec<SelectedQuestion>,
}

fn from_plan(subject_id: &str, plan: SelectionPlan) -> SubjectSelectionPlan {
    SubjectSelectionPlan {
        subject_id: subject_id.to_string(),
        requested: plan.requested,
        selected_count: plan.selected_count,
        eligible: plan.eligible,
        candidate_pool: plan.candidate_pool,
        min_cycle: plan.min_cycle,
        chapters: plan.chapters,
        types: plan.types,
        warnings: plan.warnings,
        questions: plan.questions,
    }
}

/// Allocate a total question count across subjects, then run the normal
/// subject-scoped chapter/type selection inside each subject.
pub fn select_multi(
    conn: &Connection,
    request: &MultiSelectionRequest,
) -> Result<MultiSelectionPlan> {
    if request.mode == Mode::Revision || request.mode == Mode::Practice {
        return Err(CoreError::InvalidData(
            "mixed-subject selection supports timed test modes only".into(),
        ));
    }
    if request.subjects.is_empty() {
        return Err(CoreError::InvalidData(
            "at least one subject is required".into(),
        ));
    }
    let eligibility = request.eligibility.unwrap_or(Eligibility::Test);

    let mut capacities = HashMap::new();
    for subject in &request.subjects {
        let scope = Scope {
            subject_id: Some(subject.subject_id.clone()),
            chapters: subject.chapters.clone(),
            ..Default::default()
        };
        capacities.insert(
            subject.subject_id.clone(),
            eligible_questions(conn, &scope, eligibility)?.len(),
        );
    }

    let weights: Vec<(String, f64)> = request
        .subjects
        .iter()
        .map(|subject| (subject.subject_id.clone(), subject.weight))
        .collect();
    let subject_quotas = allocate_capped(&weights, request.count, &capacities);

    let mut plans = Vec::new();
    let mut all_questions = Vec::new();
    let mut warnings = Vec::new();
    for (index, subject) in request.subjects.iter().enumerate() {
        let quota = subject_quotas
            .get(&subject.subject_id)
            .copied()
            .unwrap_or(0);
        let plan = select(
            conn,
            &SelectionRequest {
                mode: request.mode,
                scope: Scope {
                    subject_id: Some(subject.subject_id.clone()),
                    chapters: subject.chapters.clone(),
                    ..Default::default()
                },
                eligibility,
                count: quota,
                allocation: subject.allocation.clone(),
                type_mix: subject.type_mix,
                seed: request.seed.wrapping_add(index as u64),
            },
        )?;
        warnings.extend(plan.warnings.iter().cloned());
        all_questions.extend(plan.questions.iter().cloned());
        plans.push(from_plan(&subject.subject_id, plan));
    }

    Ok(MultiSelectionPlan {
        mode: request.mode,
        requested: request.count,
        selected_count: plans.iter().map(|plan| plan.selected_count).sum(),
        subjects: plans,
        warnings,
        questions: all_questions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::test_support::add_options;

    fn add_subject_question(conn: &Connection, subject: &str, chapter: &str, id: &str, qno: i64) {
        conn.execute(
            "INSERT OR IGNORE INTO subjects (id, code, name) VALUES (?1, ?1, ?1)",
            [subject],
        )
        .unwrap();
        conn.execute(
            "INSERT OR IGNORE INTO chapters (id, subject_id, name, slug)
             VALUES (?1, ?2, ?1, ?1)",
            [chapter, subject],
        )
        .unwrap();
        conn.execute(
            "INSERT OR IGNORE INTO collections (id, subject_id, exam, title, kind)
             VALUES (?1, ?2, 'JEE Main', 'Mixed practice', 'yearly')",
            rusqlite::params![format!("{subject}:c1"), subject],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO questions
                (id, subject_id, chapter_id, collection_id, qno, type, stem_md,
                 test_eligible, practice_eligible)
             VALUES (?1, ?2, ?3, ?4, ?5, 'mcq', 'Mixed question', 1, 1)",
            rusqlite::params![id, subject, chapter, format!("{subject}:c1"), qno],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO question_answers (question_id, kind, text_value)
             VALUES (?1, 'text', 'B')",
            [id],
        )
        .unwrap();
        add_options(conn, id, &["B"]);
    }

    #[test]
    fn allocates_across_subjects_and_keeps_coverage_isolated() {
        let conn = open_in_memory().unwrap();
        add_subject_question(&conn, "phy", "phy:mechanics", "phy:mechanics:001", 1);
        add_subject_question(&conn, "phy", "phy:mechanics", "phy:mechanics:002", 2);
        add_subject_question(&conn, "math", "math:algebra", "math:algebra:001", 1);
        add_subject_question(&conn, "math", "math:algebra", "math:algebra:002", 2);

        let request = MultiSelectionRequest {
            mode: Mode::Mini,
            subjects: vec![
                SubjectSelection {
                    subject_id: "phy".into(),
                    chapters: vec!["phy:mechanics".into()],
                    weight: 1.0,
                    allocation: ChapterAllocation::Equal,
                    type_mix: None,
                },
                SubjectSelection {
                    subject_id: "math".into(),
                    chapters: vec!["math:algebra".into()],
                    weight: 1.0,
                    allocation: ChapterAllocation::Equal,
                    type_mix: None,
                },
            ],
            count: 4,
            eligibility: Some(Eligibility::Test),
            seed: 1,
        };
        let plan = select_multi(&conn, &request).unwrap();
        assert_eq!(plan.selected_count, 4);
        assert_eq!(
            plan.subjects
                .iter()
                .map(|subject| subject.selected_count)
                .collect::<Vec<_>>(),
            vec![2, 2]
        );
        assert_eq!(
            plan.questions
                .iter()
                .filter(|question| question.subject_id.as_deref() == Some("math"))
                .count(),
            2
        );
    }

    #[test]
    fn subject_weights_change_the_quota() {
        let conn = open_in_memory().unwrap();
        for index in 1..=5 {
            add_subject_question(
                &conn,
                "phy",
                "phy:mechanics",
                &format!("phy:mechanics:00{index}"),
                index,
            );
        }
        for index in 1..=5 {
            add_subject_question(
                &conn,
                "math",
                "math:algebra",
                &format!("math:algebra:00{index}"),
                index,
            );
        }
        let request = MultiSelectionRequest {
            mode: Mode::Mini,
            subjects: vec![
                SubjectSelection {
                    subject_id: "phy".into(),
                    chapters: vec!["phy:mechanics".into()],
                    weight: 3.0,
                    allocation: ChapterAllocation::Equal,
                    type_mix: None,
                },
                SubjectSelection {
                    subject_id: "math".into(),
                    chapters: vec!["math:algebra".into()],
                    weight: 1.0,
                    allocation: ChapterAllocation::Equal,
                    type_mix: None,
                },
            ],
            count: 4,
            eligibility: Some(Eligibility::Test),
            seed: 1,
        };
        let plan = select_multi(&conn, &request).unwrap();
        assert_eq!(plan.subjects[0].selected_count, 3);
        assert_eq!(plan.subjects[1].selected_count, 1);
    }
}
