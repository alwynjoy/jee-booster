-- P13: explicit mode membership for user-imported questions.
CREATE TABLE question_modes (
    question_id  TEXT NOT NULL REFERENCES questions(id) ON DELETE CASCADE,
    mode         TEXT NOT NULL,
    PRIMARY KEY (question_id, mode)
);

CREATE INDEX idx_question_modes_mode
    ON question_modes (mode);
