import { useEffect, useState } from "react";
import type { ChapterEntry } from "../lib/commands";
import { getPracticeSession, listChapters, startPractice } from "../lib/commands";
import { ChapterPicker } from "./ChapterPicker";

import { PRACTICE_RESUME_KEY } from "../lib/practice";

export function PracticePage() {
  const [chapters, setChapters] = useState<ChapterEntry[]>([]);
  const [selected, setSelected] = useState<string[]>([]);
  const [resumeId, setResumeId] = useState<string | null>(null);
  const [starting, setStarting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    listChapters("phy")
      .then((entries) => {
        setChapters(entries);
        setSelected(
          entries.filter((entry) => !entry.isRemoved).map((entry) => entry.id),
        );
      })
      .catch((reason: unknown) =>
        setError(reason instanceof Error ? reason.message : "Could not load chapters."),
      );
    const stored = window.localStorage.getItem(PRACTICE_RESUME_KEY);
    if (stored) {
      getPracticeSession(stored)
        .then((session) => {
          if (!session.endedAt) setResumeId(stored);
          else window.localStorage.removeItem(PRACTICE_RESUME_KEY);
        })
        .catch(() => window.localStorage.removeItem(PRACTICE_RESUME_KEY));
    }
  }, []);

  const start = async () => {
    if (selected.length === 0) return;
    setStarting(true);
    setError(null);
    try {
      const practice = await startPractice({
        scope: {
          subjectId: "phy",
          chapters: selected,
          collections: [],
          years: [],
          types: [],
          includeRemoved: false,
          excludeQuestionIds: [],
        },
        allocation: "equal",
        seed: Date.now() % 1_000_000,
      });
      window.localStorage.setItem(PRACTICE_RESUME_KEY, practice.sessionId);
      window.location.hash = `#/practice/${practice.sessionId}`;
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : "Could not start practice.");
    } finally {
      setStarting(false);
    }
  };

  return (
    <section className="practice-page">
      <header className="builder-header">
        <div>
          <p className="eyebrow">Practice</p>
          <h1>One question at a time</h1>
          <p className="builder-description">
            Untimed practice with instant checks, separate coverage and no negative
            marking. Pick the chapters you want to work through.
          </p>
        </div>
      </header>

      {resumeId && (
        <div className="attempt-created panel" role="status">
          <div>
            <p className="eyebrow">Saved session</p>
            <h2>Continue where you left off</h2>
            <p className="muted">
              The current question, checked items and coverage are already saved.
            </p>
          </div>
          <a className="btn btn-primary" href={`#/practice/${resumeId}`}>
            Resume practice
          </a>
        </div>
      )}

      {error && (
        <div className="alert" role="alert">
          {error}
        </div>
      )}

      <div className="builder-layout">
        <div className="builder-controls panel">
          <ChapterPicker
            chapters={chapters}
            selected={selected}
            onChange={setSelected}
            title="Practice chapters"
            description="Practice coverage is separate from every timed mode."
          />
          <div className="builder-actions">
            <button
              type="button"
              className="btn btn-primary btn-large"
              disabled={starting || selected.length === 0}
              onClick={start}
            >
              {starting ? "Starting…" : "Start practice"}
            </button>
            <p className="muted">{selected.length} chapters in scope.</p>
          </div>
        </div>
        <aside className="builder-preview panel">
          <p className="eyebrow">Practice rules</p>
          <h2>How a session works</h2>
          <ul className="instruction-list">
            <li>One question at a time, untimed.</li>
            <li>Check reveals the answer and written/video solution.</li>
            <li>Coverage is recorded once per checked item.</li>
            <li>Wrong answers enter the mistake notebook once.</li>
            <li>Re-checking never double-counts coverage or mistakes.</li>
            <li>Progress is saved locally and can be resumed.</li>
          </ul>
        </aside>
      </div>
    </section>
  );
}
