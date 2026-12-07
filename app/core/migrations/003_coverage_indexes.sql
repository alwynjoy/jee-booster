-- P5: coverage lookups are per question across modes.
CREATE INDEX IF NOT EXISTS idx_coverage_question
    ON coverage (question_id, mode);
