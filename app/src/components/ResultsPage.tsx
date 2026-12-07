import { useEffect, useState } from "react";
import type { AttemptSummary, WeakChapter } from "../lib/commands";
import { getAttemptResults, listWeakChapters } from "../lib/commands";
import { formatDuration, modeLabel } from "../lib/labels";

export function ResultsPage({ attemptId }: { attemptId: string }) {
  const [summary, setSummary] = useState<AttemptSummary | null>(null);
  const [weak, setWeak] = useState<WeakChapter[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    Promise.all([
      getAttemptResults(attemptId),
      listWeakChapters("phy", 5).catch(() => []),
    ])
      .then(([nextSummary, nextWeak]) => {
        if (!active) return;
        setSummary(nextSummary);
        setWeak(nextWeak);
      })
      .catch((reason: unknown) => {
        if (!active) return;
        setError(
          reason instanceof Error ? reason.message : "Could not load the result.",
        );
      });
    return () => {
      active = false;
    };
  }, [attemptId]);

  if (error) {
    return (
      <section className="panel placeholder-panel">
        <p className="eyebrow">Results</p>
        <h1>Result unavailable</h1>
        <p className="muted">{error}</p>
        <div className="hero-actions">
          <a className="btn btn-primary" href={`#/test/${attemptId}`}>
            Resume test
          </a>
          <a className="btn btn-secondary" href="#/history">
            History
          </a>
        </div>
      </section>
    );
  }

  if (!summary) {
    return (
      <section className="panel placeholder-panel">
        <p className="eyebrow">Results</p>
        <h1>Loading result…</h1>
      </section>
    );
  }

  return (
    <section className="results-page">
      <header className="builder-header">
        <div>
          <p className="eyebrow">{modeLabel(summary.mode)}</p>
          <h1>Result</h1>
          <p className="builder-description">
            {summary.submittedAt
              ? `Submitted ${summary.submittedAt}`
              : "Attempt summary"}
          </p>
        </div>
        <a className="btn btn-secondary" href="#/history">
          History
        </a>
      </header>

      <div className="result-hero panel">
        <div className="result-score">
          <strong>{summary.score}</strong>
          <span>out of {summary.maxScore}</span>
        </div>
        <div className="result-metrics">
          <Metric label="Correct" value={summary.correct} tone="green" />
          <Metric label="Incorrect" value={summary.incorrect} tone="red" />
          <Metric label="Unattempted" value={summary.unattempted} />
          <Metric label="Accuracy" value={`${summary.accuracy.toFixed(1)}%`} />
          <Metric label="Time used" value={formatDuration(summary.usedSec)} />
        </div>
        <div className="hero-actions">
          <a className="btn btn-primary" href={`#/review/${summary.id}`}>
            Review answers
          </a>
          <a className="btn btn-secondary" href="#/build">
            Create another test
          </a>
        </div>
      </div>

      <div className="results-grid">
        <section className="panel results-panel">
          <div className="panel-heading">
            <div>
              <p className="eyebrow">Breakdown</p>
              <h2>Subject performance</h2>
            </div>
          </div>
          <div className="chapter-table">
            <div className="chapter-table-head">
              <span>Subject</span>
              <span>Correct</span>
              <span>Incorrect</span>
              <span>Unattempted</span>
              <span>Score</span>
            </div>
            {(summary.subjects ?? []).map((subject) => (
              <div key={subject.subjectId} className="chapter-table-row">
                <span>{subject.subjectName}</span>
                <span>{subject.correct}</span>
                <span>{subject.incorrect}</span>
                <span>{subject.unattempted}</span>
                <span>
                  {subject.score}/{subject.maxScore}
                </span>
              </div>
            ))}
          </div>
        </section>

        <section className="panel results-panel">
          <div className="panel-heading">
            <div>
              <p className="eyebrow">Breakdown</p>
              <h2>Chapter performance</h2>
            </div>
          </div>
          <div className="chapter-table">
            <div className="chapter-table-head">
              <span>Chapter</span>
              <span>Correct</span>
              <span>Incorrect</span>
              <span>Unattempted</span>
              <span>Score</span>
            </div>
            {summary.chapters.map((chapter) => (
              <div
                key={chapter.chapterId ?? "unassigned"}
                className="chapter-table-row"
              >
                <span>{chapter.chapterName ?? "Unassigned"}</span>
                <span>{chapter.correct}</span>
                <span>{chapter.incorrect}</span>
                <span>{chapter.unattempted}</span>
                <span>
                  {chapter.score}/{chapter.maxScore}
                </span>
              </div>
            ))}
          </div>
        </section>

        <section className="panel results-panel">
          <div className="panel-heading">
            <div>
              <p className="eyebrow">Focus</p>
              <h2>Weak chapters</h2>
            </div>
          </div>
          {weak.length === 0 ? (
            <p className="muted">
              Attempt more questions to build weak-chapter suggestions.
            </p>
          ) : (
            <div className="weak-list">
              {weak.map((chapter) => (
                <div key={chapter.chapterId ?? "unassigned"} className="weak-row">
                  <div>
                    <strong>{chapter.chapterName ?? "Unassigned"}</strong>
                    <small>
                      {chapter.correct}/{chapter.correct + chapter.incorrect} correct
                    </small>
                  </div>
                  <span>{chapter.accuracy.toFixed(0)}%</span>
                </div>
              ))}
            </div>
          )}
        </section>
      </div>
    </section>
  );
}

function Metric({
  label,
  value,
  tone,
}: {
  label: string;
  value: string | number;
  tone?: "green" | "red";
}) {
  return (
    <div className={tone ? `result-metric ${tone}` : "result-metric"}>
      <span>{label}</span>
      <strong>{value}</strong>
    </div>
  );
}
