import { useCallback, useEffect, useState } from "react";
import type { ExamQuestion, PracticeCheckResult } from "../lib/commands";
import {
  checkPracticeAnswer,
  endPracticeSession,
  getPracticeItem,
  getPracticeSession,
  nextPracticeQuestion,
} from "../lib/commands";
import { ExternalLinkButton } from "./ExternalLinkButton";
import { RichText } from "./RichText";
import { QuestionPlayer } from "./QuestionPlayer";

import { PRACTICE_RESUME_KEY } from "../lib/practice";

export function PracticeSessionPage({ sessionId }: { sessionId: string }) {
  const [question, setQuestion] = useState<ExamQuestion | null>(null);
  const [response, setResponse] = useState<unknown>(null);
  const [result, setResult] = useState<PracticeCheckResult | null>(null);
  const [loading, setLoading] = useState(true);
  const [checking, setChecking] = useState(false);
  const [advancing, setAdvancing] = useState(false);
  const [complete, setComplete] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    try {
      const session = await getPracticeSession(sessionId);
      if (session.endedAt) {
        setComplete(true);
        setLoading(false);
        return;
      }
      const last = session.items[session.items.length - 1];
      if (last) {
        const item = await getPracticeItem(sessionId, last.questionId);
        setQuestion(item.question);
        setResponse(item.question.response ?? null);
        if (item.checked) {
          setResult(await checkPracticeAnswer(sessionId, last.questionId, null));
        }
      } else {
        const next = await nextPracticeQuestion(sessionId);
        if (next) {
          setQuestion(next.question);
          setResponse(null);
        } else {
          setComplete(true);
        }
      }
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : "Could not load practice.");
    } finally {
      setLoading(false);
    }
  }, [sessionId]);

  useEffect(() => {
    const timer = window.setTimeout(() => {
      void load();
    }, 0);
    return () => window.clearTimeout(timer);
  }, [load]);

  const check = async () => {
    if (!question || checking) return;
    setChecking(true);
    setError(null);
    try {
      const checked = await checkPracticeAnswer(sessionId, question.id, response);
      setResult(checked);
      setResponse(checked.question.response ?? response);
    } catch (reason) {
      setError(
        reason instanceof Error ? reason.message : "Could not check the answer.",
      );
    } finally {
      setChecking(false);
    }
  };

  const next = async () => {
    setAdvancing(true);
    setError(null);
    try {
      const question = await nextPracticeQuestion(sessionId);
      if (question) {
        setQuestion(question.question);
        setResponse(null);
        setResult(null);
      } else {
        setComplete(true);
      }
    } catch (reason) {
      setError(
        reason instanceof Error ? reason.message : "Could not load the next question.",
      );
    } finally {
      setAdvancing(false);
    }
  };

  const finish = async () => {
    try {
      await endPracticeSession(sessionId);
    } catch {
      // Ending an already-ended session is harmless.
    }
    window.localStorage.removeItem(PRACTICE_RESUME_KEY);
    window.location.hash = "#/practice";
  };

  if (loading) {
    return (
      <section className="exam-shell panel exam-centred">
        <p className="eyebrow">Practice</p>
        <h1>Loading practice…</h1>
      </section>
    );
  }

  if (complete) {
    return (
      <section className="exam-shell panel exam-centred submitted-panel">
        <p className="eyebrow">Practice</p>
        <h1>Session complete</h1>
        <p className="muted">
          You have reached the end of this practice scope. Coverage and mistakes are
          already saved.
        </p>
        <div className="hero-actions">
          <button type="button" className="btn btn-primary" onClick={finish}>
            Back to practice
          </button>
          <a className="btn btn-secondary" href="#/browse">
            Browse questions
          </a>
        </div>
      </section>
    );
  }

  if (!question) {
    return (
      <section className="exam-shell panel exam-centred">
        <p className="eyebrow">Practice</p>
        <h1>No question available</h1>
        <p className="muted">{error}</p>
        <button type="button" className="btn btn-primary" onClick={finish}>
          Back to practice
        </button>
      </section>
    );
  }

  return (
    <section className="practice-session">
      <header className="practice-topbar">
        <div>
          <p className="eyebrow">Practice</p>
          <strong>Instant check · separate coverage</strong>
        </div>
        <button type="button" className="btn btn-secondary btn-small" onClick={finish}>
          End session
        </button>
      </header>

      {error && (
        <div className="alert" role="alert">
          {error}
        </div>
      )}

      <div className="practice-card panel">
        <QuestionPlayer
          question={question}
          response={response}
          onResponse={setResponse}
          onClear={() => setResponse(null)}
          disabled={result !== null}
          correctLetters={result?.answer.letters ?? []}
        />

        {result ? (
          <div
            className={
              result.correct ? "practice-result correct" : "practice-result wrong"
            }
          >
            <div className="practice-result-head">
              <strong>{result.correct ? "Correct" : "Incorrect"}</strong>
              <span>{result.marks > 0 ? `+${result.marks}` : result.marks} marks</span>
            </div>
            <p>
              Correct answer:{" "}
              <strong>
                {result.answer.letters.length > 0
                  ? result.answer.letters.join(", ")
                  : result.answer.kind === "range"
                    ? `${result.answer.min ?? "−∞"} – ${result.answer.max ?? "∞"}`
                    : (result.answer.exact ?? result.answer.text ?? "See solution")}
              </strong>
            </p>
            {result.solutionMd.trim() && (
              <section className="solution-block">
                <h3>Solution</h3>
                <RichText text={result.solutionMd} />
              </section>
            )}
            {result.solutionUrl && (
              <ExternalLinkButton
                url={result.solutionUrl}
                label="Open video solution"
              />
            )}
            <div className="builder-actions">
              <button
                type="button"
                className="btn btn-primary"
                disabled={advancing}
                onClick={next}
              >
                {advancing ? "Loading…" : "Next question →"}
              </button>
              <button type="button" className="btn btn-secondary" onClick={finish}>
                End session
              </button>
            </div>
          </div>
        ) : (
          <div className="builder-actions">
            <button
              type="button"
              className="btn btn-primary btn-large"
              disabled={checking || response === null}
              onClick={check}
            >
              {checking ? "Checking…" : "Check answer"}
            </button>
          </div>
        )}
      </div>
    </section>
  );
}
