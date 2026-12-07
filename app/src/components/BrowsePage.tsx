import { useEffect, useMemo, useState } from "react";
import type {
  BrowseFilter,
  BrowsePage as BrowsePageResult,
  ChapterEntry,
  QuestionDetail,
} from "../lib/commands";
import {
  assetUrl,
  browseQuestions,
  getQuestionDetail,
  listChapters,
  reportQuestion,
  unreportQuestion,
} from "../lib/commands";
import { ExternalLinkButton } from "./ExternalLinkButton";
import { RichText } from "./RichText";

const PAGE_SIZE = 20;

const EMPTY_FILTER: BrowseFilter = {
  search: "",
  subjectId: "phy",
  chapters: [],
  collections: [],
  years: [],
  types: [],
  figures: null,
  includeDuplicates: false,
  includeRemoved: false,
  limit: PAGE_SIZE,
  offset: 0,
};

export function BrowsePage() {
  const [chapters, setChapters] = useState<ChapterEntry[]>([]);
  const [filter, setFilter] = useState<BrowseFilter>(EMPTY_FILTER);
  const [result, setResult] = useState<BrowsePageResult | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [busyQuestion, setBusyQuestion] = useState<string | null>(null);
  const [detail, setDetail] = useState<QuestionDetail | null>(null);
  const [detailLoading, setDetailLoading] = useState(false);
  const [detailError, setDetailError] = useState<string | null>(null);

  useEffect(() => {
    listChapters("phy")
      .then(setChapters)
      .catch(() => setChapters([]));
  }, []);

  useEffect(() => {
    let active = true;
    const timer = window.setTimeout(() => {
      setLoading(true);
      browseQuestions(filter)
        .then((page) => {
          if (!active) return;
          setResult(page);
          setError(null);
        })
        .catch((reason: unknown) => {
          if (!active) return;
          setError(
            reason instanceof Error
              ? reason.message
              : "Could not load the question bank.",
          );
        })
        .finally(() => {
          if (active) setLoading(false);
        });
    }, 220);
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [filter]);

  const patch = (next: Partial<BrowseFilter>) =>
    setFilter((current) => ({ ...current, ...next, offset: 0 }));

  const openDetail = async (questionId: string) => {
    setDetailLoading(true);
    setDetailError(null);
    try {
      setDetail(await getQuestionDetail(questionId));
    } catch (reason) {
      setDetailError(
        reason instanceof Error ? reason.message : "Could not load the question.",
      );
    } finally {
      setDetailLoading(false);
    }
  };

  useEffect(() => {
    if (!detail) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") setDetail(null);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [detail]);

  const toggleReport = async (questionId: string, reported: boolean) => {
    setBusyQuestion(questionId);
    try {
      if (reported) {
        await unreportQuestion(questionId);
      } else {
        await reportQuestion(questionId, "Reported from the question browser");
      }
      setResult((current) =>
        current
          ? {
              ...current,
              items: current.items.map((item) =>
                item.id === questionId ? { ...item, isReported: !reported } : item,
              ),
            }
          : current,
      );
    } catch (reason) {
      setError(
        reason instanceof Error ? reason.message : "Could not update the report.",
      );
    } finally {
      setBusyQuestion(null);
    }
  };

  const total = result?.total ?? 0;
  const pageStart = (result?.offset ?? 0) + 1;
  const pageEnd = Math.min((result?.offset ?? 0) + (result?.items.length ?? 0), total);
  const chapterOptions = useMemo(
    () => chapters.filter((chapter) => !chapter.isRemoved),
    [chapters],
  );

  return (
    <section className="browse-page">
      <header className="builder-header">
        <div>
          <p className="eyebrow">Question Browser</p>
          <h1>Search the read-only bank</h1>
          <p className="builder-description">
            Find a question by text, chapter, type or figure availability. Report
            anything that looks wrong; reports stay local for the build-time review
            queue.
          </p>
        </div>
        <span className="pill">Read-only</span>
      </header>

      <div className="browse-filters panel">
        <label className="search-field browse-search">
          <span className="sr-only">Search questions</span>
          <input
            type="search"
            placeholder="Search question text or chapter…"
            value={filter.search ?? ""}
            onChange={(event) => patch({ search: event.target.value })}
          />
        </label>
        <label className="input-field">
          <span>Chapter</span>
          <select
            value={filter.chapters[0] ?? ""}
            aria-label="Filter by chapter"
            onChange={(event) =>
              patch({
                chapters: event.target.value ? [event.target.value] : [],
              })
            }
          >
            <option value="">All chapters</option>
            {chapterOptions.map((chapter) => (
              <option key={chapter.id} value={chapter.id}>
                {chapter.name}
              </option>
            ))}
          </select>
        </label>
        <label className="input-field">
          <span>Type</span>
          <select
            value={filter.types[0] ?? ""}
            aria-label="Filter by question type"
            onChange={(event) =>
              patch({
                types: event.target.value
                  ? [event.target.value as BrowseFilter["types"][number]]
                  : [],
              })
            }
          >
            <option value="">All types</option>
            <option value="mcq">MCQ</option>
            <option value="numerical">Numerical</option>
            <option value="msq">MSQ</option>
          </select>
        </label>
        <label className="input-field">
          <span>Figures</span>
          <select
            value={filter.figures === null ? "" : filter.figures ? "with" : "without"}
            aria-label="Filter by figures"
            onChange={(event) =>
              patch({
                figures:
                  event.target.value === "" ? null : event.target.value === "with",
              })
            }
          >
            <option value="">Any</option>
            <option value="with">With figures</option>
            <option value="without">Without figures</option>
          </select>
        </label>
      </div>

      {error && (
        <div className="alert" role="alert">
          {error}
        </div>
      )}

      <div className="browse-meta">
        <span>
          {loading
            ? "Searching…"
            : total === 0
              ? "No questions found"
              : `${pageStart}–${pageEnd} of ${total.toLocaleString()}`}
        </span>
      </div>

      <div className="browse-list">
        {(result?.items ?? []).map((question) => (
          <article
            key={question.id}
            className="browse-card panel browse-card-clickable"
            role="button"
            tabIndex={0}
            aria-label={`Open question from ${question.chapterName ?? "the question bank"}`}
            onClick={() => void openDetail(question.id)}
            onKeyDown={(event) => {
              if (event.key === "Enter" || event.key === " ") {
                event.preventDefault();
                void openDetail(question.id);
              }
            }}
          >
            <div className="browse-card-head">
              <div className="badge-row">
                <span className="type-pill">{question.qType.toUpperCase()}</span>
                {question.figureCount > 0 && (
                  <span className="soft-badge">{question.figureCount} figure</span>
                )}
                {question.isReported && (
                  <span className="soft-badge warn">Reported</span>
                )}
                {!question.hasAnswer && (
                  <span className="soft-badge warn">No answer</span>
                )}
              </div>
              <span className="open-hint">Open question →</span>
            </div>
            <RichText text={question.stemMd} className="browse-stem" />
            <div className="browse-card-foot">
              <span>
                {[question.chapterName, question.sourceTitle, question.year]
                  .filter(Boolean)
                  .join(" · ")}
                {question.qno ? ` · Q${question.qno}` : ""}
              </span>
              <button
                type="button"
                className="btn btn-quiet btn-small"
                disabled={busyQuestion === question.id}
                onClick={(event) => {
                  event.stopPropagation();
                  void toggleReport(question.id, question.isReported);
                }}
              >
                {question.isReported ? "Remove report" : "Report question"}
              </button>
            </div>
          </article>
        ))}
      </div>

      {total > PAGE_SIZE && (
        <div className="pagination">
          <button
            type="button"
            className="btn btn-secondary"
            disabled={filter.offset === 0}
            onClick={() =>
              setFilter((current) => ({
                ...current,
                offset: Math.max(0, current.offset - PAGE_SIZE),
              }))
            }
          >
            Previous
          </button>
          <span>
            Page {Math.floor(filter.offset / PAGE_SIZE) + 1} of{" "}
            {Math.ceil(total / PAGE_SIZE)}
          </span>
          <button
            type="button"
            className="btn btn-secondary"
            disabled={filter.offset + PAGE_SIZE >= total}
            onClick={() =>
              setFilter((current) => ({
                ...current,
                offset: current.offset + PAGE_SIZE,
              }))
            }
          >
            Next
          </button>
        </div>
      )}

      {detailLoading && (
        <div className="modal-backdrop">
          <div className="question-modal">
            <p className="muted">Loading question…</p>
          </div>
        </div>
      )}

      {detailError && (
        <div className="modal-backdrop">
          <div className="question-modal" role="dialog" aria-modal="true">
            <div className="modal-head">
              <h2>Could not load question</h2>
              <button
                type="button"
                className="modal-close"
                aria-label="Close question"
                onClick={() => setDetailError(null)}
              >
                ×
              </button>
            </div>
            <p className="muted">{detailError}</p>
          </div>
        </div>
      )}

      {detail && (
        <QuestionDialog
          detail={detail}
          busy={busyQuestion === detail.question.id}
          onClose={() => setDetail(null)}
          onReport={() => void toggleReport(detail.question.id, detail.isReported)}
        />
      )}
    </section>
  );
}

function QuestionDialog({
  detail,
  busy,
  onClose,
  onReport,
}: {
  detail: QuestionDetail;
  busy: boolean;
  onClose: () => void;
  onReport: () => void;
}) {
  const { question, answer } = detail;
  const richOptions = question.options.some(
    (option) =>
      option.textMd.length > 60 || /[$\\]|\\frac|\\sqrt|\^|_/.test(option.textMd),
  );
  const answerText = answer
    ? answer.letters.length > 0
      ? `Option ${answer.letters.join(", ")}`
      : answer.kind === "range"
        ? `${answer.min ?? "−∞"} to ${answer.max ?? "∞"}${answer.tolerance ? ` (±${answer.tolerance})` : ""}`
        : answer.kind === "exact"
          ? `${answer.exact ?? "—"}`
          : (answer.text ?? "—")
    : "No stored answer";

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div
        className="question-modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="question-dialog-title"
        onClick={(event) => event.stopPropagation()}
      >
        <div className="modal-head">
          <div>
            <p className="eyebrow">Question review</p>
            <h2 id="question-dialog-title">
              {[question.chapterName, question.sourceTitle, question.year]
                .filter(Boolean)
                .join(" · ")}
              {question.qno ? ` · Q${question.qno}` : ""}
            </h2>
          </div>
          <button
            type="button"
            className="modal-close"
            aria-label="Close question"
            onClick={onClose}
          >
            ×
          </button>
        </div>

        <RichText text={question.stemMd} className="detail-stem" />

        {question.figures.length > 0 && (
          <div className="figure-grid">
            {question.figures.map((path) => (
              <img key={path} src={assetUrl(path)} alt="Question figure" />
            ))}
          </div>
        )}

        {question.ocrStatus !== "ok" && question.sourceImage && (
          <div className="source-fallback">
            <p className="muted">Source image fallback</p>
            <img src={assetUrl(question.sourceImage)} alt="Question source fallback" />
          </div>
        )}

        {question.options.length > 0 && (
          <div className={richOptions ? "option-list two-column" : "option-list"}>
            {question.options.map((option) => {
              const correct = answer?.letters.includes(option.label) ?? false;
              return (
                <div
                  key={option.label}
                  className={correct ? "option-row correct" : "option-row"}
                >
                  <span className="option-label">{option.label}</span>
                  <RichText text={option.textMd} />
                  {correct && <span className="correct-flag">Correct</span>}
                </div>
              );
            })}
          </div>
        )}

        <div className="answer-block">
          <span>Correct answer</span>
          <strong>{answerText}</strong>
        </div>

        {detail.solutionMd.trim() && (
          <section className="solution-block">
            <h3>Solution</h3>
            <RichText text={detail.solutionMd} />
          </section>
        )}

        {detail.solutionUrl && (
          <ExternalLinkButton url={detail.solutionUrl} label="Open video solution" />
        )}

        <div className="modal-actions">
          <button
            type="button"
            className="btn btn-quiet btn-small"
            disabled={busy}
            onClick={onReport}
          >
            {detail.isReported ? "Remove report" : "Report question"}
          </button>
          <button type="button" className="btn btn-secondary" onClick={onClose}>
            Close
          </button>
        </div>
      </div>
    </div>
  );
}
