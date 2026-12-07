pub mod attempts;
pub mod blueprints;
pub mod browse;
pub mod chapters;
pub mod collections;
pub mod coverage;
pub mod custom_import;
pub mod db;
pub mod error;
pub mod import;
pub mod mistakes;
pub mod mode;
pub mod models;
pub mod multi_selection;
pub mod practice;
pub mod scope;
pub mod selection;
pub mod settings;
pub mod subject_framework;
pub mod subjects;
pub mod weak;

#[cfg(test)]
mod flow_tests;
#[cfg(test)]
mod test_support;

pub use attempts::{
    AnswerView, AttemptDeleteResult, AttemptReview, AttemptSummary, ChapterResult,
    CreateMultiTestRequest, CreateTestRequest, ExamAttempt, ExamOption, ExamQuestion,
    MarkingScheme, ReviewQuestion, RevisionRequest, SaveResponseResult, TestConfig,
    attempt_summary, begin_attempt, create_multi_test, create_revision_attempt, create_test,
    delete_attempt, discard_attempt, get_exam_attempt, history, mark_question_visited,
    review_attempt, save_response, set_question_mark, submit_attempt,
};
pub use blueprints::{JEE_PHYSICS_WEIGHTS, equal_weights, jee_physics_weights, validate_weights};
pub use browse::{
    BrowseFilter, BrowsePage, BrowseQuestion, QuestionDetail, ReportEntry, browse_questions,
    question_detail, report_question, reported_question_ids, reports, unreport_question,
};
pub use chapters::{ChapterEntry, chapters, rank_chapters};
pub use collections::{CollectionEntry, collections};
pub use coverage::{
    ChapterProgress, CoverageProgress, CoverageRow, coverage_rows, progress, record_selected,
    release_attempt, reserve_questions, reserved_question_ids, reset_coverage,
};
pub use custom_import::{
    CustomImportPreview, CustomImportResult, CustomRowResult, import_custom_questions,
    preview_custom_import,
};
pub use db::{SCHEMA_VERSION, open, open_in_memory, schema_version};
pub use error::{CoreError, Result};
pub use import::{
    ImportPreview, ImportResult, import_pack, import_seed_if_needed, preview_import,
    resolve_asset_path,
};
pub use mistakes::{
    BookmarkEntry, MistakeEntry, list_bookmarks, list_mistakes, revision_question_ids, set_bookmark,
};
pub use mode::{Mode, QuestionType};
pub use models::Meta;
pub use multi_selection::{
    MultiSelectionPlan, MultiSelectionRequest, SubjectSelection, SubjectSelectionPlan, select_multi,
};
pub use practice::{
    PracticeCheckResult, PracticeConfig, PracticeItemQuestion, PracticeItemView, PracticeQuestion,
    PracticeSessionView, check_practice_answer, end_practice_session, next_practice_question,
    practice_item_question, practice_session, start_practice,
};
pub use scope::{Eligibility, EligibleQuestion, Scope, eligible_question_ids, eligible_questions};
pub use selection::{
    ChapterAllocation, ChapterCount, ChapterDistribution, ChapterWeight, SelectedQuestion,
    SelectionPlan, SelectionRequest, SelectionWarning, TypeDistribution, TypeMix, select,
};
pub use settings::{
    ImportProgressResult, ProgressExport, SettingsSnapshot, export_progress, import_progress,
    reset_student_data, set_setting, settings,
};
pub use subject_framework::{CHEMISTRY, MATHEMATICS, SubjectFramework, framework_weights};
pub use subjects::{SubjectOverview, subjects_overview};
pub use weak::{WeakChapter, weak_chapters};
