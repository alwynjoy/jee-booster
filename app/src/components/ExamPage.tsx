import { useCallback, useEffect, useReducer, useRef, useState } from "react";
import type { AttemptSummary } from "../lib/commands";
import {
  beginAttempt,
  discardAttempt,
  getAttemptResults,
  getExamAttempt,
  markQuestionVisited,
  saveResponse,
  setQuestionMark,
  submitAttempt,
} from "../lib/commands";
import {
  currentQuestion,
  examCounts,
  examReducer,
  formatClock,
  initialExamState,
  paletteStatus,
} from "../lib/exam";
import { QuestionPlayer } from "./QuestionPlayer";

export function ExamPage({ attemptId }: { attemptId: string }) {
  const [state, dispatch] = useReducer(examReducer, initialExamState);
  const [confirmOpen, setConfirmOpen] = useState(false);
  const [exitOpen, setExitOpen] = useState(false);
  const [exiting, setExiting] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);
  const submitted = useRef(false);

  const doSubmit = useCallback(async () => {
    if (submitted.current) return;
    submitted.current = true;
    dispatch({ type: "submitting" });
    try {
      const summary = await submitAttempt(attemptId);
      dispatch({ type: "submitted", summary });
    } catch (reason) {
      submitted.current = false;
      dispatch({
        type: "error",
        message:
          reason instanceof Error ? reason.message : "Could not submit the test.",
      });
    }
  }, [attemptId]);

  useEffect(() => {
    let active = true;
    getExamAttempt(attemptId)
      .then((attempt) => {
        if (!active) return;
        dispatch({ type: "load", attempt });
        if (attempt.begun && attempt.expired) {
          void doSubmit();
        }
      })
      .catch(async (reason: unknown) => {
        try {
          const summary = await getAttemptResults(attemptId);
          if (active) dispatch({ type: "submitted", summary });
        } catch {
          if (active) {
            dispatch({
              type: "error",
              message:
                reason instanceof Error
                  ? reason.message
                  : "Could not load the attempt.",
            });
          }
        }
      });
    return () => {
      active = false;
    };
  }, [attemptId, doSubmit]);

  useEffect(() => {
    if (state.phase !== "active") return;
    const timer = window.setInterval(() => dispatch({ type: "tick" }), 1000);
    return () => window.clearInterval(timer);
  }, [state.phase]);

  useEffect(() => {
    if (state.phase === "active" && state.remainingSec === 0) {
      void doSubmit();
    }
  }, [doSubmit, state.phase, state.remainingSec]);

  const question = currentQuestion(state);
  useEffect(() => {
    if (state.phase === "active" && question) {
      void markQuestionVisited(state.attempt?.id ?? attemptId, question.id).catch(
        () => undefined,
      );
    }
  }, [attemptId, question, state.attempt?.id, state.phase]);

  const exitWithoutSubmitting = async () => {
    setExiting(true);
    setSaveError(null);
    try {
      await discardAttempt(attemptId);
      window.location.hash = "#/";
    } catch (reason) {
      setSaveError(
        reason instanceof Error ? reason.message : "Could not exit the test.",
      );
      setExiting(false);
    }
  };

  const begin = async () => {
    try {
      await beginAttempt(attemptId);
      const attempt = await getExamAttempt(attemptId);
      dispatch({ type: "load", attempt });
      dispatch({ type: "begin" });
    } catch (reason) {
      dispatch({
        type: "error",
        message: reason instanceof Error ? reason.message : "Could not start the test.",
      });
    }
  };

  const updateResponse = (response: unknown) => {
    if (!question) return;
    dispatch({ type: "response", questionId: question.id, response });
    void saveResponse(attemptId, question.id, response ?? null).catch(
      (reason: unknown) => {
        setSaveError(
          reason instanceof Error ? reason.message : "Could not save the response.",
        );
      },
    );
  };

  const clearResponse = () => {
    if (!question) return;
    dispatch({ type: "clear", questionId: question.id });
    void saveResponse(attemptId, question.id, null).catch((reason: unknown) => {
      setSaveError(
        reason instanceof Error ? reason.message : "Could not clear the response.",
      );
    });
  };

  const toggleMark = () => {
    if (!question) return;
    const marked = !state.progress[question.id]?.marked;
    dispatch({ type: "mark", questionId: question.id, marked });
    void setQuestionMark(attemptId, question.id, marked).catch((reason: unknown) => {
      setSaveError(
        reason instanceof Error ? reason.message : "Could not update the mark.",
      );
    });
  };

  if (state.phase === "loading") {
    return (
      <section className="exam-shell panel exam-centred">
        <p className="eyebrow">Exam</p>
        <h1>Loading the paper…</h1>
      </section>
    );
  }

  if (state.phase === "error") {
    return (
      <section className="exam-shell panel exam-centred">
        <p className="eyebrow">Exam</p>
        <h1>Could not open this attempt</h1>
        <p className="muted">{state.error}</p>
        <div className="hero-actions">
          <a className="btn btn-primary" href="#/">
            Back to home
          </a>
          <a className="btn btn-secondary" href="#/build">
            Create another test
          </a>
        </div>
      </section>
    );
  }

  if (state.phase === "submitted" && state.summary) {
    return <SubmittedPanel summary={state.summary} />;
  }

  if (state.phase === "instructions" && state.attempt) {
    return (
      <section className="exam-instructions panel">
        <p className="eyebrow">Instructions</p>
        <h1>{modeTitle(state.attempt.mode)}</h1>
        <p className="muted">
          The timer starts when you press Begin test. Responses and marks save
          automatically, so you can resume after closing the app.
        </p>
        {saveError && (
          <div className="alert" role="alert">
            {saveError}
          </div>
        )}
        <div className="instruction-grid">
          <div>
            <span>Questions</span>
            <strong>{state.attempt.questions.length}</strong>
          </div>
          <div>
            <span>Duration</span>
            <strong>
              {state.attempt.durationSec
                ? formatClock(state.attempt.durationSec)
                : "Untimed"}
            </strong>
          </div>
          <div>
            <span>Sections</span>
            <strong>
              {Array.from(
                new Set(state.attempt.questions.map((entry) => entry.section)),
              ).join(" / ")}
            </strong>
          </div>
        </div>
        <ul className="instruction-list">
          <li>MCQ: +4 correct, −1 incorrect, 0 unattempted.</li>
          <li>MSQ: +4 only for the exact correct set, 0 otherwise.</li>
          <li>Numerical: +4 correct, 0 incorrect.</li>
          <li>Use the palette to move between questions and mark for review.</li>
          <li>The paper submits automatically when the timer reaches zero.</li>
          <li>Answers and solutions are not visible during the test.</li>
        </ul>
        <div className="hero-actions">
          <button type="button" className="btn btn-primary btn-large" onClick={begin}>
            Begin test
          </button>
          <button
            type="button"
            className="btn btn-secondary"
            onClick={() => setExitOpen(true)}
          >
            Exit without submitting
          </button>
        </div>
      </section>
    );
  }

  if (state.phase === "submitting" || state.phase === "submitted") {
    return (
      <section className="exam-shell panel exam-centred">
        <p className="eyebrow">Submitting</p>
        <h1>Scoring the paper…</h1>
      </section>
    );
  }

  if (!state.attempt || !question) {
    return (
      <section className="exam-shell panel exam-centred">
        <h1>This paper has no questions.</h1>
        <a className="btn btn-primary" href="#/">
          Back to home
        </a>
      </section>
    );
  }

  const progress = state.progress[question.id];
  const counts = examCounts(state);
  const subjects = Array.from(
    new Map(
      state.attempt.questions.map((entry) => [
        entry.subjectId,
        { id: entry.subjectId, name: entry.subjectName },
      ]),
    ).values(),
  );
  const currentSubject = question.subjectId;
  const subjectQuestions = state.attempt.questions.filter(
    (entry) => entry.subjectId === currentSubject,
  );
  const sections = Array.from(new Set(subjectQuestions.map((entry) => entry.section)));
  const currentSection = question.section;
  const firstIndexOfSection = (section: string) =>
    state.attempt?.questions.findIndex(
      (entry) => entry.subjectId === currentSubject && entry.section === section,
    ) ?? 0;
  const firstIndexOfSubject = (subjectId: string) =>
    state.attempt?.questions.findIndex((entry) => entry.subjectId === subjectId) ?? 0;
  const warning = state.remainingSec <= 300;

  return (
    <section className="exam-shell">
      <header className="exam-topbar">
        <div className="exam-title">
          <span className="brand-mark">JEE</span>
          <div>
            <strong>{modeTitle(state.attempt.mode)}</strong>
            <small>
              {counts.answered}/{state.attempt.questions.length} answered
            </small>
          </div>
        </div>
        <div
          className={warning ? "exam-timer warning" : "exam-timer"}
          role="timer"
          aria-live="off"
        >
          <span>Time left</span>
          <strong>{formatClock(state.remainingSec)}</strong>
        </div>
        <div className="exam-actions">
          <button
            type="button"
            className="btn btn-quiet btn-small"
            onClick={() => setExitOpen(true)}
          >
            Exit test
          </button>
          <button
            type="button"
            className="btn btn-primary"
            onClick={() => setConfirmOpen(true)}
          >
            Submit
          </button>
        </div>
      </header>

      <div className="exam-body">
        <main className="exam-question-panel">
          {subjects.length > 1 && (
            <div className="subject-tabs" role="tablist" aria-label="Subjects">
              {subjects.map((subject) => (
                <button
                  key={subject.id}
                  type="button"
                  role="tab"
                  aria-selected={currentSubject === subject.id}
                  className={currentSubject === subject.id ? "active" : ""}
                  onClick={() =>
                    dispatch({
                      type: "navigate",
                      index: firstIndexOfSubject(subject.id),
                    })
                  }
                >
                  {subject.name}
                </button>
              ))}
            </div>
          )}

          <div className="section-tabs" role="tablist" aria-label="Sections">
            {sections.map((section) => (
              <button
                key={section}
                type="button"
                role="tab"
                aria-selected={currentSection === section}
                className={currentSection === section ? "active" : ""}
                onClick={() =>
                  dispatch({ type: "navigate", index: firstIndexOfSection(section) })
                }
              >
                Section {section}
              </button>
            ))}
          </div>

          {saveError && (
            <div className="alert" role="alert">
              {saveError}
            </div>
          )}

          <QuestionPlayer
            question={question}
            response={progress?.response ?? null}
            onResponse={updateResponse}
            onClear={clearResponse}
          />

          <footer className="exam-footer">
            <button
              type="button"
              className="btn btn-secondary"
              disabled={state.current === 0}
              onClick={() => dispatch({ type: "navigate", index: state.current - 1 })}
            >
              ← Previous
            </button>
            <button
              type="button"
              className="btn btn-quiet"
              onClick={toggleMark}
              aria-pressed={progress?.marked ?? false}
            >
              {progress?.marked ? "Unmark review" : "Mark for review"}
            </button>
            <button
              type="button"
              className="btn btn-primary"
              onClick={() => {
                if (state.current === state.attempt!.questions.length - 1) {
                  setConfirmOpen(true);
                } else {
                  dispatch({ type: "navigate", index: state.current + 1 });
                }
              }}
            >
              {state.current === state.attempt.questions.length - 1
                ? "Review & submit"
                : "Save & Next →"}
            </button>
          </footer>
        </main>

        <aside className="exam-palette panel" aria-label="Question palette">
          <h2>Question palette</h2>
          <div className="palette-legend">
            <span className="palette-dot answered" /> Answered
            <span className="palette-dot unanswered" /> Not answered
            <span className="palette-dot marked" /> Marked
            <span className="palette-dot notVisited" /> Not visited
          </div>
          {sections.map((section) => (
            <div key={section} className="palette-section">
              <p className="eyebrow">Section {section}</p>
              <div className="palette-grid">
                {state.attempt!.questions.map((entry, index) =>
                  entry.subjectId === currentSubject && entry.section === section ? (
                    <button
                      key={entry.id}
                      type="button"
                      className={[
                        "palette-cell",
                        paletteStatus(state.progress[entry.id]),
                        index === state.current ? "current" : "",
                      ]
                        .filter(Boolean)
                        .join(" ")}
                      aria-label={`Question ${entry.position}, ${paletteStatus(
                        state.progress[entry.id],
                      )}`}
                      onClick={() => dispatch({ type: "navigate", index })}
                    >
                      {entry.position}
                    </button>
                  ) : null,
                )}
              </div>
            </div>
          ))}
          <div className="palette-summary">
            <span>Answered {counts.answered}</span>
            <span>Unanswered {counts.unanswered}</span>
            <span>Marked {counts.marked}</span>
          </div>
        </aside>
      </div>

      {confirmOpen && (
        <div className="modal-backdrop" onClick={() => setConfirmOpen(false)}>
          <div
            className="question-modal submit-modal"
            role="dialog"
            aria-modal="true"
            aria-labelledby="submit-title"
            onClick={(event) => event.stopPropagation()}
          >
            <div className="modal-head">
              <div>
                <p className="eyebrow">Submit paper</p>
                <h2 id="submit-title">Are you sure?</h2>
              </div>
              <button
                type="button"
                className="modal-close"
                aria-label="Close submit dialog"
                onClick={() => setConfirmOpen(false)}
              >
                ×
              </button>
            </div>
            <div className="submit-summary">
              <div>
                <span>Answered</span>
                <strong>{counts.answered}</strong>
              </div>
              <div>
                <span>Unanswered</span>
                <strong>{counts.unanswered}</strong>
              </div>
              <div>
                <span>Marked</span>
                <strong>{counts.marked}</strong>
              </div>
              <div>
                <span>Not visited</span>
                <strong>{counts.notVisited}</strong>
              </div>
            </div>
            <p className="muted">
              Answers and solutions become available after submission. This action
              cannot be undone.
            </p>
            <div className="modal-actions modal-actions-split">
              <button
                type="button"
                className="btn btn-quiet"
                onClick={() => {
                  setConfirmOpen(false);
                  setExitOpen(true);
                }}
              >
                Exit without submitting
              </button>
              <div className="inline-actions">
                <button
                  type="button"
                  className="btn btn-secondary"
                  onClick={() => setConfirmOpen(false)}
                >
                  Keep working
                </button>
                <button
                  type="button"
                  className="btn btn-primary"
                  onClick={() => {
                    setConfirmOpen(false);
                    void doSubmit();
                  }}
                >
                  Submit paper
                </button>
              </div>
            </div>
          </div>
        </div>
      )}
      {exitOpen && (
        <div className="modal-backdrop" onClick={() => !exiting && setExitOpen(false)}>
          <div
            className="question-modal submit-modal"
            role="dialog"
            aria-modal="true"
            aria-labelledby="exit-title"
            onClick={(event) => event.stopPropagation()}
          >
            <div className="modal-head">
              <div>
                <p className="eyebrow">Leave paper</p>
                <h2 id="exit-title">Exit without submitting?</h2>
              </div>
              <button
                type="button"
                className="modal-close"
                aria-label="Close exit dialog"
                disabled={exiting}
                onClick={() => setExitOpen(false)}
              >
                ×
              </button>
            </div>
            <p>
              This test will not be scored. No coverage or mistakes will be recorded,
              and its questions will be released for later tests.
            </p>
            {saveError && (
              <div className="alert" role="alert">
                {saveError}
              </div>
            )}
            <div className="modal-actions">
              <button
                type="button"
                className="btn btn-secondary"
                disabled={exiting}
                onClick={() => setExitOpen(false)}
              >
                Keep working
              </button>
              <button
                type="button"
                className="btn btn-danger"
                disabled={exiting}
                onClick={() => void exitWithoutSubmitting()}
              >
                {exiting ? "Exiting…" : "Exit test"}
              </button>
            </div>
          </div>
        </div>
      )}
    </section>
  );
}

function SubmittedPanel({ summary }: { summary: AttemptSummary }) {
  return (
    <section className="exam-shell panel exam-centred submitted-panel">
      <p className="eyebrow">Submitted</p>
      <h1>Paper complete</h1>
      <div className="result-score">
        <strong>{summary.score}</strong>
        <span>out of {summary.maxScore}</span>
      </div>
      <div className="preview-metrics">
        <div>
          <span>Correct</span>
          <strong>{summary.correct}</strong>
        </div>
        <div>
          <span>Incorrect</span>
          <strong>{summary.incorrect}</strong>
        </div>
        <div>
          <span>Unattempted</span>
          <strong>{summary.unattempted}</strong>
        </div>
        <div>
          <span>Accuracy</span>
          <strong>{summary.accuracy.toFixed(1)}%</strong>
        </div>
      </div>
      <p className="muted">
        Review the paper question by question or continue from History.
      </p>
      <div className="hero-actions">
        <a className="btn btn-primary" href={`#/results/${summary.id}`}>
          View result
        </a>
        <a className="btn btn-secondary" href={`#/review/${summary.id}`}>
          Review answers
        </a>
        <a className="btn btn-quiet" href="#/history">
          History
        </a>
      </div>
    </section>
  );
}

function modeTitle(mode: AttemptSummary["mode"]): string {
  switch (mode) {
    case "mini":
      return "Mini Mock";
    case "chapter":
      return "Chapter-wise Test";
    case "custom":
      return "Custom Test";
    case "rank_booster":
      return "Rank Booster";
    case "revision":
      return "Revision";
    case "practice":
      return "Practice";
  }
}
