-- ============================================================================
-- JEE Booster — initial schema (v1)
-- Content tables are imported/versioned; student tables are user-owned.
-- ============================================================================

-- ---------------------------------------------------------------------------
-- Content
-- ---------------------------------------------------------------------------

CREATE TABLE subjects (
    id          TEXT PRIMARY KEY,
    code        TEXT NOT NULL UNIQUE,
    name        TEXT NOT NULL,
    sort_order  INTEGER NOT NULL DEFAULT 0,
    is_active   INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE subject_weights (
    exam        TEXT NOT NULL,
    subject_id  TEXT NOT NULL REFERENCES subjects(id),
    weight      REAL NOT NULL,
    PRIMARY KEY (exam, subject_id)
);

CREATE TABLE chapters (
    id                TEXT PRIMARY KEY,
    subject_id        TEXT NOT NULL REFERENCES subjects(id),
    name              TEXT NOT NULL,
    slug              TEXT NOT NULL,
    class_level       INTEGER,
    sort_order        INTEGER NOT NULL DEFAULT 0,
    syllabus_version  TEXT,
    is_removed        INTEGER NOT NULL DEFAULT 0,
    UNIQUE (subject_id, slug)
);

CREATE TABLE collections (
    id                TEXT PRIMARY KEY,
    subject_id        TEXT NOT NULL REFERENCES subjects(id),
    exam              TEXT NOT NULL,
    year              INTEGER,
    title             TEXT NOT NULL,
    kind              TEXT NOT NULL,
    source_pdf        TEXT,
    source_sha256     TEXT,
    pipeline_version  TEXT,
    imported_at       TEXT
);

CREATE TABLE sources (
    id              TEXT PRIMARY KEY,
    collection_id   TEXT NOT NULL REFERENCES collections(id),
    file_path       TEXT NOT NULL,
    sha256          TEXT NOT NULL,
    ocr_model       TEXT,
    ocr_version     TEXT,
    imported_at     TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE questions (
    id                  TEXT PRIMARY KEY,
    subject_id          TEXT NOT NULL REFERENCES subjects(id),
    chapter_id          TEXT REFERENCES chapters(id),
    collection_id       TEXT REFERENCES collections(id),
    qno                 INTEGER,
    type                TEXT NOT NULL CHECK (type IN ('mcq', 'numerical', 'msq')),
    stem_md             TEXT NOT NULL DEFAULT '',
    origin              TEXT NOT NULL DEFAULT 'bundled'
                        CHECK (origin IN ('bundled', 'pack', 'user')),
    status              TEXT NOT NULL DEFAULT 'active'
                        CHECK (status IN ('active', 'retired', 'excluded')),
    official_status     TEXT NOT NULL DEFAULT 'normal'
                        CHECK (official_status IN ('normal', 'bonus', 'dropped')),
    test_eligible       INTEGER NOT NULL DEFAULT 1,
    practice_eligible   INTEGER NOT NULL DEFAULT 1,
    revision            INTEGER NOT NULL DEFAULT 1,
    content_hash        TEXT,
    duplicate_cluster_id TEXT,
    duplicate_of        TEXT REFERENCES questions(id),
    solution_url        TEXT,
    solution_md         TEXT,
    source_image        TEXT,
    source_page         INTEGER,
    ocr_status          TEXT NOT NULL DEFAULT 'ok',
    created_at          TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at          TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE question_options (
    question_id  TEXT NOT NULL REFERENCES questions(id) ON DELETE CASCADE,
    label        TEXT NOT NULL,
    text_md      TEXT NOT NULL,
    is_correct   INTEGER NOT NULL DEFAULT 0,
    sort_order   INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (question_id, label)
);

CREATE TABLE question_answers (
    question_id  TEXT PRIMARY KEY REFERENCES questions(id) ON DELETE CASCADE,
    kind         TEXT NOT NULL CHECK (kind IN ('exact', 'range', 'text')),
    exact_value  TEXT,
    min_value    REAL,
    max_value    REAL,
    tolerance    REAL,
    text_value   TEXT,
    note         TEXT
);

CREATE TABLE question_chapters (
    question_id  TEXT NOT NULL REFERENCES questions(id) ON DELETE CASCADE,
    chapter_id   TEXT NOT NULL REFERENCES chapters(id),
    is_primary   INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (question_id, chapter_id)
);

CREATE TABLE question_figures (
    id           TEXT PRIMARY KEY,
    question_id  TEXT NOT NULL REFERENCES questions(id) ON DELETE CASCADE,
    path         TEXT NOT NULL,
    width        INTEGER,
    height       INTEGER,
    alt          TEXT,
    sort_order   INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE question_links (
    id           TEXT PRIMARY KEY,
    question_id  TEXT NOT NULL REFERENCES questions(id) ON DELETE CASCADE,
    kind         TEXT NOT NULL CHECK (kind IN ('video', 'solution', 'source')),
    url          TEXT NOT NULL,
    label        TEXT
);

CREATE TABLE blueprints (
    id              TEXT PRIMARY KEY,
    subject_id      TEXT NOT NULL REFERENCES subjects(id),
    exam            TEXT NOT NULL,
    name            TEXT NOT NULL,
    effective_year  INTEGER
);

CREATE TABLE blueprint_weights (
    blueprint_id  TEXT NOT NULL REFERENCES blueprints(id) ON DELETE CASCADE,
    chapter_id    TEXT NOT NULL REFERENCES chapters(id),
    weight        REAL NOT NULL,
    PRIMARY KEY (blueprint_id, chapter_id)
);

CREATE TABLE removed_topics (
    collection_id  TEXT NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
    qno            INTEGER NOT NULL,
    reason         TEXT,
    PRIMARY KEY (collection_id, qno)
);

CREATE TABLE duplicate_clusters (
    id                    TEXT PRIMARY KEY,
    canonical_question_id TEXT NOT NULL REFERENCES questions(id),
    match_score           REAL,
    status                TEXT NOT NULL DEFAULT 'resolved'
                          CHECK (status IN ('resolved', 'review')),
    reason                TEXT
);

CREATE TABLE content_packs (
    id            TEXT PRIMARY KEY,
    version       TEXT NOT NULL,
    subject       TEXT,
    year          INTEGER,
    pack_type     TEXT NOT NULL,
    manifest_json TEXT NOT NULL,
    imported_at   TEXT NOT NULL DEFAULT (datetime('now')),
    status        TEXT NOT NULL DEFAULT 'installed'
);

CREATE TABLE content_meta (
    key    TEXT PRIMARY KEY,
    value  TEXT
);

-- ---------------------------------------------------------------------------
-- Student
-- ---------------------------------------------------------------------------

CREATE TABLE profile (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    created_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE attempts (
    id            TEXT PRIMARY KEY,
    mode          TEXT NOT NULL
                  CHECK (mode IN ('mini', 'chapter', 'custom', 'revision', 'rank_booster')),
    config_json   TEXT NOT NULL DEFAULT '{}',
    started_at    TEXT NOT NULL,
    submitted_at  TEXT,
    duration_sec  INTEGER,
    score         REAL,
    max_score     REAL,
    status        TEXT NOT NULL DEFAULT 'active'
                  CHECK (status IN ('active', 'submitted', 'abandoned'))
);

CREATE TABLE attempt_questions (
    attempt_id      TEXT NOT NULL REFERENCES attempts(id) ON DELETE CASCADE,
    question_id     TEXT NOT NULL,
    position        INTEGER NOT NULL,
    section         TEXT,
    response_json   TEXT,
    correct_at_time INTEGER,
    marks_at_time   REAL,
    time_spent_sec  INTEGER,
    PRIMARY KEY (attempt_id, question_id)
);

CREATE TABLE practice_sessions (
    id              TEXT PRIMARY KEY,
    config_json     TEXT NOT NULL DEFAULT '{}',
    started_at      TEXT NOT NULL,
    last_active_at  TEXT,
    ended_at        TEXT
);

CREATE TABLE practice_items (
    id                 TEXT PRIMARY KEY,
    session_id         TEXT NOT NULL REFERENCES practice_sessions(id) ON DELETE CASCADE,
    question_id        TEXT NOT NULL,
    response_json      TEXT,
    checked_at         TEXT,
    correct            INTEGER,
    coverage_recorded  INTEGER NOT NULL DEFAULT 0,
    mistake_recorded   INTEGER NOT NULL DEFAULT 0,
    UNIQUE (session_id, question_id)
);

CREATE TABLE mistake_events (
    id           TEXT PRIMARY KEY,
    source_type  TEXT NOT NULL CHECK (source_type IN ('attempt', 'practice', 'revision')),
    source_id    TEXT NOT NULL,
    question_id  TEXT NOT NULL,
    created_at   TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE (source_type, source_id, question_id)
);

CREATE TABLE coverage (
    mode           TEXT NOT NULL,
    question_id    TEXT NOT NULL,
    seen_count     INTEGER NOT NULL DEFAULT 0,
    cycle          INTEGER NOT NULL DEFAULT 0,
    first_seen_at  TEXT,
    last_seen_at   TEXT,
    PRIMARY KEY (mode, question_id)
);

CREATE TABLE bookmarks (
    question_id  TEXT PRIMARY KEY,
    created_at   TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE mistake_history (
    question_id    TEXT PRIMARY KEY,
    wrong_count    INTEGER NOT NULL DEFAULT 0,
    last_wrong_at  TEXT
);

CREATE TABLE settings (
    key    TEXT PRIMARY KEY,
    value  TEXT
);

CREATE TABLE schema_meta (
    key    TEXT PRIMARY KEY,
    value  TEXT
);

-- ---------------------------------------------------------------------------
-- Indexes
-- ---------------------------------------------------------------------------

CREATE INDEX idx_questions_subject_chapter
    ON questions (subject_id, chapter_id);

CREATE INDEX idx_questions_collection_qno
    ON questions (collection_id, qno);

CREATE INDEX idx_questions_eligible
    ON questions (test_eligible, status);

CREATE INDEX idx_questions_duplicate
    ON questions (duplicate_cluster_id);

CREATE INDEX idx_attempts_status
    ON attempts (status);

CREATE INDEX idx_attempt_questions_question
    ON attempt_questions (question_id);

CREATE INDEX idx_coverage_mode_cycle
    ON coverage (mode, cycle);

CREATE INDEX idx_practice_items_question
    ON practice_items (question_id);

CREATE INDEX idx_mistake_events_question
    ON mistake_events (question_id);
