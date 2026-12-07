import { useEffect, useState } from "react";
import type {
  AppPaths,
  AttemptSummary,
  BookmarkEntry,
  MistakeEntry,
  WeakChapter,
} from "../lib/commands";
import { modeLabel } from "../lib/labels";
import { JEE_MARKING } from "../lib/marking";
import {
  createRevisionAttempt,
  deleteAttempt,
  exportProgress,
  importProgress,
  listBookmarks,
  listHistory,
  listMistakes,
  listWeakChapters,
  setBookmark,
} from "../lib/commands";

type HistoryTab = "attempts" | "mistakes" | "bookmarks";

export function HistoryPage({
  tab,
  paths,
}: {
  tab: HistoryTab;
  paths: AppPaths | null;
}) {
  const [history, setHistory] = useState<AttemptSummary[]>([]);
  const [mistakes, setMistakes] = useState<MistakeEntry[]>([]);
  const [bookmarks, setBookmarks] = useState<BookmarkEntry[]>([]);
  const [weak, setWeak] = useState<WeakChapter[]>([]);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [status, setStatus] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [backupPath, setBackupPath] = useState("");
  const [replace, setReplace] = useState(true);
  const [pendingDelete, setPendingDelete] = useState<AttemptSummary | null>(null);
  const [deleting, setDeleting] = useState(false);
  const [refresh, setRefresh] = useState(0);

  useEffect(() => {
    let active = true;
    const timer = window.setTimeout(() => {
      setLoading(true);
      setSelected(new Set());
      setStatus(null);
      Promise.all([
        listHistory().catch(() => []),
        listWeakChapters("phy", 6).catch(() => []),
        listMistakes("phy").catch(() => []),
        listBookmarks("phy").catch(() => []),
      ])
        .then(([nextHistory, nextWeak, nextMistakes, nextBookmarks]) => {
          if (!active) return;
          setHistory(nextHistory);
          setWeak(nextWeak);
          setMistakes(nextMistakes);
          setBookmarks(nextBookmarks);
        })
        .finally(() => {
          if (active) setLoading(false);
        });
    }, 0);
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [tab, refresh]);

  const items = tab === "mistakes" ? mistakes : tab === "bookmarks" ? bookmarks : [];
  const allSelected = items.length > 0 && selected.size === items.length;

  const toggle = (id: string) => {
    setSelected((current) => {
      const next = new Set(current);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  const toggleAll = () => {
    setSelected(
      allSelected ? new Set() : new Set(items.map((item) => item.questionId)),
    );
  };

  const removeAttempt = async () => {
    if (!pendingDelete) return;
    setDeleting(true);
    try {
      const result = await deleteAttempt(pendingDelete.id);
      setStatus(
        `Attempt deleted. ${result.coverageRemoved} unseen question(s) restored${result.coverageDecremented ? `, ${result.coverageDecremented} shared coverage row(s) updated` : ""}.`,
      );
      setPendingDelete(null);
      setRefresh((value) => value + 1);
    } catch (reason) {
      setStatus(
        reason instanceof Error ? reason.message : "Could not delete the attempt.",
      );
    } finally {
      setDeleting(false);
    }
  };

  const revise = async () => {
    if (selected.size === 0) return;
    try {
      const attempt = await createRevisionAttempt({
        source: tab,
        questionIds: [...selected],
        marking: JEE_MARKING,
      });
      window.location.hash = `#/test/${attempt.id}`;
    } catch (reason) {
      setStatus(reason instanceof Error ? reason.message : "Could not start revision.");
    }
  };

  const removeBookmark = async (questionId: string) => {
    try {
      await setBookmark(questionId, false);
      setBookmarks((current) =>
        current.filter((entry) => entry.questionId !== questionId),
      );
      setSelected((current) => {
        const next = new Set(current);
        next.delete(questionId);
        return next;
      });
    } catch (reason) {
      setStatus(
        reason instanceof Error ? reason.message : "Could not remove bookmark.",
      );
    }
  };

  const exportBackup = async () => {
    try {
      await exportProgress(backupPath);
      setStatus(`Progress exported to ${backupPath}`);
    } catch (reason) {
      setStatus(
        reason instanceof Error ? reason.message : "Could not export progress.",
      );
    }
  };

  const importBackup = async () => {
    try {
      const result = await importProgress(backupPath, replace);
      setStatus(
        result.replaced ? "Progress imported and replaced." : "Progress merged.",
      );
      setHistory(await listHistory());
    } catch (reason) {
      setStatus(
        reason instanceof Error ? reason.message : "Could not import progress.",
      );
    }
  };

  return (
    <section className="history-page">
      <header className="builder-header">
        <div>
          <p className="eyebrow">Progress</p>
          <h1>History and review</h1>
          <p className="builder-description">
            Resume active papers, review submitted attempts, and work through mistakes
            or bookmarks.
          </p>
        </div>
      </header>

      <nav className="history-tabs" aria-label="Progress sections">
        <a className={tab === "attempts" ? "active" : ""} href="#/history">
          Attempts
        </a>
        <a className={tab === "mistakes" ? "active" : ""} href="#/mistakes">
          Mistakes <span>{mistakes.length}</span>
        </a>
        <a className={tab === "bookmarks" ? "active" : ""} href="#/bookmarks">
          Bookmarks <span>{bookmarks.length}</span>
        </a>
      </nav>

      {status && (
        <p className="success-note" role="status">
          {status}
        </p>
      )}

      {loading ? (
        <p className="muted">Loading progress…</p>
      ) : tab === "attempts" ? (
        <div className="history-grid">
          <section className="panel history-panel">
            <div className="panel-heading">
              <div>
                <p className="eyebrow">Attempts</p>
                <h2>
                  {history.length} paper{history.length === 1 ? "" : "s"}
                </h2>
              </div>
            </div>
            {history.length === 0 ? (
              <p className="empty-note">No attempts yet.</p>
            ) : (
              <div className="attempt-list">
                {history.map((attempt) => (
                  <div key={attempt.id} className="attempt-row">
                    <div>
                      <strong>{modeLabel(attempt.mode)}</strong>
                      <small>
                        {attempt.startedAt} · {attempt.status}
                      </small>
                    </div>
                    <div className="attempt-score">
                      {attempt.status === "submitted" ? (
                        <>
                          <strong>
                            {attempt.score}/{attempt.maxScore}
                          </strong>
                          <small>{attempt.accuracy.toFixed(0)}% accuracy</small>
                        </>
                      ) : (
                        <span className={`soft-badge ${attempt.status}`}>
                          {attempt.status}
                        </span>
                      )}
                    </div>
                    <div className="inline-actions">
                      {attempt.status === "active" && (
                        <a
                          className="btn btn-primary btn-small"
                          href={`#/test/${attempt.id}`}
                        >
                          Resume
                        </a>
                      )}
                      {attempt.status === "submitted" && (
                        <>
                          <a
                            className="btn btn-quiet btn-small"
                            href={`#/results/${attempt.id}`}
                          >
                            Result
                          </a>
                          <a
                            className="btn btn-quiet btn-small"
                            href={`#/review/${attempt.id}`}
                          >
                            Review
                          </a>
                        </>
                      )}
                      <button
                        type="button"
                        className="btn btn-danger btn-small"
                        onClick={() => setPendingDelete(attempt)}
                      >
                        Delete
                      </button>
                    </div>
                  </div>
                ))}
              </div>
            )}
          </section>

          <section className="panel history-panel">
            <div className="panel-heading">
              <div>
                <p className="eyebrow">Focus</p>
                <h2>Weak chapters</h2>
              </div>
            </div>
            {weak.length === 0 ? (
              <p className="empty-note">
                Submit a paper to build weak-chapter suggestions.
              </p>
            ) : (
              <div className="weak-list">
                {weak.map((chapter) => (
                  <div key={chapter.chapterId ?? "unassigned"} className="weak-row">
                    <div>
                      <strong>{chapter.chapterName ?? "Unassigned"}</strong>
                      <small>{chapter.mistakes} mistake(s)</small>
                    </div>
                    <span>{chapter.accuracy.toFixed(0)}%</span>
                  </div>
                ))}
              </div>
            )}
          </section>

          <section className="panel history-panel backup-panel">
            <div className="panel-heading">
              <div>
                <p className="eyebrow">Backup</p>
                <h2>Progress export / import</h2>
              </div>
            </div>
            <label className="input-field">
              <span>Progress file path</span>
              <input
                type="text"
                value={
                  backupPath || (paths?.dataDir ? `${paths.dataDir}/progress.json` : "")
                }
                onChange={(event) => setBackupPath(event.target.value)}
              />
            </label>
            <label className="check-row">
              <input
                type="checkbox"
                checked={replace}
                onChange={(event) => setReplace(event.target.checked)}
              />
              <span>Replace existing progress on import</span>
            </label>
            <div className="inline-actions">
              <button
                type="button"
                className="btn btn-primary btn-small"
                onClick={() => void exportBackup()}
              >
                Export
              </button>
              <button
                type="button"
                className="btn btn-secondary btn-small"
                onClick={() => void importBackup()}
              >
                Import
              </button>
            </div>
          </section>
        </div>
      ) : (
        <section className="panel history-panel">
          <div className="panel-heading">
            <div>
              <p className="eyebrow">{tab === "mistakes" ? "Mistakes" : "Bookmarks"}</p>
              <h2>
                {items.length} question{items.length === 1 ? "" : "s"}
              </h2>
            </div>
            <div className="inline-actions">
              <button
                type="button"
                className="btn btn-quiet btn-small"
                onClick={toggleAll}
              >
                {allSelected ? "Clear" : "Select all"}
              </button>
              <button
                type="button"
                className="btn btn-primary btn-small"
                disabled={selected.size === 0}
                onClick={() => void revise()}
              >
                Revise selected ({selected.size})
              </button>
            </div>
          </div>
          {items.length === 0 ? (
            <p className="empty-note">
              {tab === "mistakes"
                ? "No mistakes recorded yet."
                : "No bookmarked questions yet."}
            </p>
          ) : (
            <div className="review-list">
              {tab === "mistakes"
                ? mistakes.map((entry) => (
                    <div key={entry.questionId} className="study-row">
                      <label className="study-check">
                        <input
                          type="checkbox"
                          checked={selected.has(entry.questionId)}
                          onChange={() => toggle(entry.questionId)}
                        />
                      </label>
                      <div className="study-copy">
                        <strong>{entry.chapterName ?? "Unassigned"}</strong>
                        <p>{entry.stemMd}</p>
                        <small>
                          Wrong {entry.wrongCount} time
                          {entry.wrongCount === 1 ? "" : "s"}
                          {entry.lastWrongAt ? ` · last ${entry.lastWrongAt}` : ""}
                        </small>
                      </div>
                    </div>
                  ))
                : bookmarks.map((entry) => (
                    <div key={entry.questionId} className="study-row">
                      <label className="study-check">
                        <input
                          type="checkbox"
                          checked={selected.has(entry.questionId)}
                          onChange={() => toggle(entry.questionId)}
                        />
                      </label>
                      <div className="study-copy">
                        <strong>{entry.chapterName ?? "Unassigned"}</strong>
                        <p>{entry.stemMd}</p>
                        <small>{entry.sourceTitle ?? "Question bank"}</small>
                      </div>
                      <button
                        type="button"
                        className="btn btn-quiet btn-small"
                        onClick={() => void removeBookmark(entry.questionId)}
                      >
                        Remove
                      </button>
                    </div>
                  ))}
            </div>
          )}
        </section>
      )}

      {pendingDelete && (
        <div
          className="modal-backdrop"
          onClick={() => !deleting && setPendingDelete(null)}
        >
          <div
            className="question-modal submit-modal"
            role="dialog"
            aria-modal="true"
            aria-labelledby="delete-attempt-title"
            onClick={(event) => event.stopPropagation()}
          >
            <div className="modal-head">
              <div>
                <p className="eyebrow">Delete attempt</p>
                <h2 id="delete-attempt-title">Delete this attempt?</h2>
              </div>
              <button
                type="button"
                className="modal-close"
                aria-label="Close delete dialog"
                disabled={deleting}
                onClick={() => setPendingDelete(null)}
              >
                ×
              </button>
            </div>
            <p>
              Responses, results and mistakes from this attempt will be removed.
              Questions that were only used here return to the unseen pool. Shared
              questions keep their coverage.
            </p>
            <div className="modal-actions">
              <button
                type="button"
                className="btn btn-secondary"
                disabled={deleting}
                onClick={() => setPendingDelete(null)}
              >
                Cancel
              </button>
              <button
                type="button"
                className="btn btn-danger"
                disabled={deleting}
                onClick={() => void removeAttempt()}
              >
                {deleting ? "Deleting…" : "Delete attempt"}
              </button>
            </div>
          </div>
        </div>
      )}
    </section>
  );
}
