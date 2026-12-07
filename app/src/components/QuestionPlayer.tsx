import { useState } from "react";
import type { ExamQuestion } from "../lib/commands";
import { assetUrl } from "../lib/commands";
import { RichText } from "./RichText";

const KEYPAD = ["7", "8", "9", "4", "5", "6", "1", "2", "3", "0", ".", "-"];

export function QuestionPlayer({
  question,
  response,
  onResponse,
  onClear,
  disabled = false,
  correctLetters = [],
}: {
  question: ExamQuestion;
  response: unknown;
  onResponse: (response: unknown) => void;
  onClear: () => void;
  disabled?: boolean;
  correctLetters?: string[];
}) {
  const [zoom, setZoom] = useState<string | null>(null);
  const richOptions = question.options.some(
    (option) =>
      option.textMd.length > 60 || /[$\\]|\\frac|\\sqrt|\^|_/.test(option.textMd),
  );
  const numberValue =
    typeof response === "string"
      ? response
      : typeof response === "number"
        ? String(response)
        : "";
  const selectedMsq = Array.isArray(response)
    ? response.filter((value): value is string => typeof value === "string")
    : [];

  const selectMcq = (label: string) => {
    if (disabled) return;
    onResponse(response === label ? null : label);
  };

  const toggleMsq = (label: string) => {
    if (disabled) return;
    const next = selectedMsq.includes(label)
      ? selectedMsq.filter((value) => value !== label)
      : [...selectedMsq, label].sort();
    onResponse(next.length > 0 ? next : null);
  };

  const setNumber = (value: string) => {
    if (disabled) return;
    if (!/^-?\d*\.?\d*$/.test(value)) return;
    onResponse(value.trim() === "" ? null : value);
  };

  return (
    <article className="question-player">
      <header className="question-meta">
        <span className="type-pill">{question.qType.toUpperCase()}</span>
        <span>Section {question.section}</span>
        {question.chapterName && <span>{question.chapterName}</span>}
        {question.sourceTitle && (
          <span>
            {question.sourceTitle}
            {question.year ? ` ${question.year}` : ""}
          </span>
        )}
        {question.qno ? <span>Q{question.qno}</span> : null}
      </header>

      <RichText text={question.stemMd} className="exam-stem" />

      {question.figures.length > 0 && (
        <div className="exam-figures">
          {question.figures.map((path) => (
            <button
              key={path}
              type="button"
              className="figure-button"
              onClick={() => setZoom(path)}
            >
              <img src={assetUrl(path)} alt="Question figure" />
              <span>Click to zoom</span>
            </button>
          ))}
        </div>
      )}

      {question.ocrStatus !== "ok" && question.sourceImage && (
        <div className="source-fallback">
          <p className="muted">Source image fallback</p>
          <img
            src={assetUrl(question.sourceImage)}
            alt="Question source fallback"
            onClick={() => setZoom(question.sourceImage)}
          />
        </div>
      )}

      {question.qType === "mcq" && (
        <div
          className={richOptions ? "option-player two-column" : "option-player"}
          role="radiogroup"
          aria-label="Answer options"
        >
          {question.options.map((option) => {
            const selected = response === option.label;
            const correct = correctLetters.includes(option.label);
            return (
              <button
                key={option.label}
                type="button"
                role="radio"
                aria-checked={selected}
                className={[
                  "option-card",
                  selected ? "selected" : "",
                  correct ? "correct" : "",
                ]
                  .filter(Boolean)
                  .join(" ")}
                disabled={disabled}
                onClick={() => selectMcq(option.label)}
              >
                <span className="option-bubble">{option.label}</span>
                <RichText text={option.textMd} />
              </button>
            );
          })}
        </div>
      )}

      {question.qType === "msq" && (
        <div
          className={richOptions ? "option-player two-column" : "option-player"}
          role="group"
          aria-label="Answer options"
        >
          {question.options.map((option) => {
            const selected = selectedMsq.includes(option.label);
            const correct = correctLetters.includes(option.label);
            return (
              <button
                key={option.label}
                type="button"
                aria-pressed={selected}
                className={[
                  "option-card",
                  selected ? "selected" : "",
                  correct ? "correct" : "",
                ]
                  .filter(Boolean)
                  .join(" ")}
                disabled={disabled}
                onClick={() => toggleMsq(option.label)}
              >
                <span className="option-bubble checkbox">
                  {selected ? "✓" : option.label}
                </span>
                <RichText text={option.textMd} />
              </button>
            );
          })}
        </div>
      )}

      {question.qType === "numerical" && (
        <div className="numerical-answer">
          <label className="input-field">
            <span>Your answer</span>
            <input
              type="text"
              inputMode="decimal"
              value={numberValue}
              disabled={disabled}
              aria-label="Numerical answer"
              onChange={(event) => setNumber(event.target.value)}
            />
          </label>
          <div className="keypad" aria-label="Numerical keypad">
            {KEYPAD.map((key) => (
              <button
                key={key}
                type="button"
                disabled={disabled}
                onClick={() => setNumber(numberValue + key)}
              >
                {key}
              </button>
            ))}
            <button
              type="button"
              disabled={disabled}
              onClick={() => setNumber(numberValue.slice(0, -1))}
            >
              ⌫
            </button>
          </div>
        </div>
      )}

      {!disabled && (
        <div className="question-tools">
          <button
            type="button"
            className="btn btn-quiet btn-small"
            disabled={!response}
            onClick={onClear}
          >
            Clear response
          </button>
        </div>
      )}

      {zoom && (
        <div className="modal-backdrop image-lightbox" onClick={() => setZoom(null)}>
          <div
            className="lightbox-content"
            onClick={(event) => event.stopPropagation()}
          >
            <img src={assetUrl(zoom)} alt="Zoomed question figure" />
            <button
              type="button"
              className="btn btn-secondary"
              onClick={() => setZoom(null)}
            >
              Close
            </button>
          </div>
        </div>
      )}
    </article>
  );
}
