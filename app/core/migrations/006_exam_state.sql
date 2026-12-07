-- P8: persisted exam progress and instructions gate.
ALTER TABLE attempts ADD COLUMN begun INTEGER NOT NULL DEFAULT 1;
ALTER TABLE attempt_questions ADD COLUMN marked_for_review INTEGER NOT NULL DEFAULT 0;
ALTER TABLE attempt_questions ADD COLUMN visited INTEGER NOT NULL DEFAULT 0;
