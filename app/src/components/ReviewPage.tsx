import { useEffect, useMemo, useState } from "react";
import type { AttemptReview, ReviewQuestion } from "../lib/commands";
import { createRevisionAttempt, reviewAttempt, setBookmark } from "../lib/commands";
import { JEE_MARKING } from "../lib/marking";
import { ExternalLinkButton } from "./ExternalLinkButton";
import { QuestionPlayer } from "./QuestionPlayer";
import { RichText } from "./RichText";

type ReviewFilter = "all" | "correct" | "incorrect" | "unattempted" | "marked";

export function ReviewPage({ attemptId }: { attemptId: string }) {
  const [review, setReview] = useState<AttemptReview | null>(null);
  const [filter, setFilter] = useState<ReviewFilter>("all");
  const [error, setError] = useState<string | null>(null);
  const [creating, setCreating] = useState(false);

  useEffect(() => {
    let active = true;
    reviewAttempt(attemptId)
      .then((next) => {
        if (active) setReview(next);
      })
      .catch((reason: unknown) => {
        if (active) {
          setError(
            reason instanceof Error ? reason.message : "Could not load the review.",
          );
        }
      });
    return () => {
      active = false;
    };
  }, [attemptId]);

  const counts = useMemo(() => {
    const questions = review?.questions ?? [];
    return {
      all: questions.length,
      correct: questions.filter((question) => question.correct === true).length,
      incorrect: questions.filter((question) => question.correct === false).length,
      unattempted: questions.filter((question) => question.correct === null).length,
      marked: questions.filter((question) => question.question.marked).length,
    };
  }, [review]);

  const filtered = (review?.questions ?? []).filter((question) => {
    switch (filter) {
      case "correct":
        return question.correct === true;
      case "incorrect":
        return question.correct === false;
      case "unattempted":
        return question.correct === null;
      case "marked":
        return question.question.marked;
      default:
        return true;
    }
  });

  const toggleBookmark = async (question: ReviewQuestion) => {
    const bookmarked = !question.bookmarked;
    try {
      await setBookmark(question.question.id, bookmarked);
      setReview((current) =>
        current
          ? {
              ...current,
              questions: current.questions.map((entry) =>
                entry.question.id === question.question.id
                  ? { ...entry, bookmarked }
                  : entry,
              ),
            }
          : current,
      );
    } catch (reason) {
      setError(
        reason instanceof Error ? reason.message : "Could not update the bookmark.",
      );
    }
  };

  const reattemptIncorrect = async () => {
    const ids = (review?.questions ?? [])
      .filter((question) => question.correct === false)
      .map((question) => question.question.id);
    if (ids.length === 0) return;
    setCreating(true);
    try {
      const attempt = await createRevisionAttempt({
        source: "mistakes",
        questionIds: ids,
        marking: JEE_MARKING,
      });
      window.location.hash = `#/test/${attempt.id}`;
    } catch (reason) {
      setError(
        reason instanceof Error
          ? reason.message
          : "Could not create the revision test.",
      );
      setCreating(false);
    }
  };

  if (error) {
    return (
      <section className="panel placeholder-panel">
        <p className="eyebrow">Review</p>
        <h1>Review unavailable</h1>
        <p className="muted">{error}</p>
        <a className="btn btn-primary" href="#/history">
          History
        </a>
      </section>
    );
  }

  if (!review) {
    return (
      <section className="panel placeholder-panel">
        <p className="eyebrow">Review</p>
        <h1>Loading review…</h1>
      </section>
    );
  }

  return (
    <section className="review-page">
      <header className="builder-header">
        <div>
          <p className="eyebrow">Question review</p>
          <h1>
            {review.summary.score} / {review.summary.maxScore}
          </h1>
          <p className="builder-description">
            Correct {review.summary.correct} · Incorrect {review.summary.incorrect} ·
            Unattempted {review.summary.unattempted} · Accuracy{" "}
            {review.summary.accuracy.toFixed(1)}%
          </p>
        </div>
        <div className="inline-actions">
          {counts.incorrect > 0 && (
            <button
              type="button"
              className="btn btn-primary"
              disabled={creating}
              onClick={reattemptIncorrect}
            >
              {creating ? "Creating…" : `Reattempt incorrect (${counts.incorrect})`}
            </button>
          )}
          <a className="btn btn-secondary" href={`#/results/${attemptId}`}>
            Results
          </a>
        </div>
      </header>

      <div className="review-filters panel" role="tablist" aria-label="Review filters">
        {(
          [
            ["all", "All"],
            ["correct", "Correct"],
            ["incorrect", "Incorrect"],
            ["unattempted", "Unattempted"],
            ["marked", "Marked"],
          ] as Array<[ReviewFilter, string]>
        ).map(([id, label]) => (
          <button
            key={id}
            type="button"
            role="tab"
            aria-selected={filter === id}
            className={filter === id ? "active" : ""}
            onClick={() => setFilter(id)}
          >
            {label} <span>{counts[id]}</span>
          </button>
        ))}
      </div>

      {filtered.length === 0 ? (
        <p className="empty-note">No questions match this filter.</p>
      ) : (
        <div className="review-list">
          {filtered.map((question) => (
            <ReviewCard
              key={question.question.id}
              question={question}
              onBookmark={() => void toggleBookmark(question)}
            />
          ))}
        </div>
      )}
    </section>
  );
}

function ReviewCard({
  question,
  onBookmark,
}: {
  question: ReviewQuestion;
  onBookmark: () => void;
}) {
  const status =
    question.correct === true
      ? "correct"
      : question.correct === false
        ? "incorrect"
        : "unattempted";
  const answerText =
    question.answer.letters.length > 0
      ? question.answer.letters.join(", ")
      : question.answer.kind === "range"
        ? `${question.answer.min ?? "−∞"} – ${question.answer.max ?? "∞"}`
        : (question.answer.exact ?? question.answer.text ?? "—");

  return (
    <article className={`review-card panel ${status}`}>
      <div className="review-card-head">
        <span className={`review-status ${status}`}>
          {question.correct === true
            ? "Correct"
            : question.correct === false
              ? "Incorrect"
              : "Unattempted"}
        </span>
        <span className="review-marks">
          {question.marks > 0 ? `+${question.marks}` : question.marks} marks
        </span>
        <button type="button" className="btn btn-quiet btn-small" onClick={onBookmark}>
          {question.bookmarked ? "Remove bookmark" : "Bookmark"}
        </button>
      </div>

      <QuestionPlayer
        question={question.question}
        response={question.question.response}
        onResponse={() => undefined}
        onClear={() => undefined}
        disabled
        correctLetters={question.answer.letters}
      />

      <div className="answer-block">
        <span>Correct answer</span>
        <strong>{answerText}</strong>
      </div>
      <div className="answer-block answer-yours">
        <span>Your answer</span>
        <strong>
          {question.question.response == null
            ? "Unattempted"
            : Array.isArray(question.question.response)
              ? question.question.response.join(", ")
              : String(question.question.response)}
        </strong>
      </div>

      {question.solutionMd.trim() && (
        <section className="solution-block">
          <h3>Solution</h3>
          <RichText text={question.solutionMd} />
        </section>
      )}
      {question.solutionUrl && (
        <ExternalLinkButton url={question.solutionUrl} label="Open video solution" />
      )}
    </article>
  );
}
