import type {
  CoverageProgress,
  SelectionPlan,
  SelectionWarning,
} from "../lib/commands";
import type { BuilderConfig } from "../lib/builders";
import { formatDuration, durationFor } from "../lib/builders";

function warningText(warning: SelectionWarning): string {
  switch (warning.kind) {
    case "noEligible":
      return "No eligible questions match this scope. Widen the chapter or filter selection.";
    case "capped":
      return `Only ${warning.available} unseen question${warning.available === 1 ? "" : "s"} remain for ${warning.requested} requested. The test will be capped rather than repeating questions.`;
    case "chapterExhausted":
      return `${warning.chapterId ?? "A chapter"} has only ${warning.available} unseen question${warning.available === 1 ? "" : "s"} against an ideal quota of ${warning.ideal}; the quota is redistributed.`;
    case "typeShifted":
      return `${(warning.qType ?? "question").toUpperCase()} has only ${warning.available} available against ${warning.ideal}; the type split shifts automatically.`;
    case "underfilled":
      return `Only ${warning.selected} of ${warning.requested} questions could be selected.`;
  }
}

export function PreviewPanel({
  plan,
  coverage,
  config,
  loading,
  error,
}: {
  plan: SelectionPlan | null;
  coverage: CoverageProgress | null;
  config: BuilderConfig;
  loading: boolean;
  error: string | null;
}) {
  const totalSelected = plan?.selectedCount ?? 0;
  const chapters = plan?.chapters ?? [];
  const types = plan?.types ?? [];
  const warnings = plan?.warnings ?? [];
  const maxChapter = Math.max(1, ...chapters.map((chapter) => chapter.selected));

  return (
    <aside className="builder-preview panel" aria-labelledby="preview-title">
      <div className="panel-heading">
        <div>
          <p className="eyebrow">Live preview</p>
          <h2 id="preview-title">What will start</h2>
        </div>
        <span className={loading ? "status-chip" : "status-chip ready"}>
          {loading ? "Updating" : error ? "Check" : "Ready"}
        </span>
      </div>

      {error && (
        <div className="alert" role="alert">
          <strong>Could not build preview.</strong>
          <p>{error}</p>
        </div>
      )}

      {coverage && (
        <div className="coverage-summary">
          <div className="coverage-head">
            <span>Coverage in this scope</span>
            <strong>{coverage.percent.toFixed(1)}%</strong>
          </div>
          <div className="progress-track" aria-hidden="true">
            <span style={{ width: `${coverage.percent}%` }} />
          </div>
          <p className="muted">
            {coverage.seen.toLocaleString()} seen · {coverage.unseen.toLocaleString()}{" "}
            unseen of {coverage.total.toLocaleString()}
          </p>
        </div>
      )}

      <div className="preview-metrics">
        <div>
          <span>Questions</span>
          <strong>{totalSelected || plan?.requested || 0}</strong>
        </div>
        <div>
          <span>Duration</span>
          <strong>{formatDuration(durationFor(config))}</strong>
        </div>
        <div>
          <span>Unseen pool</span>
          <strong>{plan?.candidatePool ?? "—"}</strong>
        </div>
      </div>

      {plan && chapters.some((chapter) => chapter.selected > 0) && (
        <div className="preview-block">
          <div className="preview-block-head">
            <h3>Chapter distribution</h3>
            <span className="muted">{plan.selectedCount} selected</span>
          </div>
          <div className="distribution-list">
            {chapters
              .filter((chapter) => chapter.selected > 0)
              .sort((left, right) => right.selected - left.selected)
              .map((chapter) => (
                <div key={chapter.chapterId} className="distribution-row">
                  <span className="distribution-name">
                    {chapter.chapterId.replace("phy:", "").replace(/-/g, " ")}
                  </span>
                  <span className="distribution-bar">
                    <span
                      style={{
                        width: `${Math.max(4, (chapter.selected / maxChapter) * 100)}%`,
                      }}
                    />
                  </span>
                  <strong>{chapter.selected}</strong>
                </div>
              ))}
          </div>
        </div>
      )}

      {plan && types.some((entry) => entry.selected > 0) && (
        <div className="preview-block">
          <div className="preview-block-head">
            <h3>Type split</h3>
          </div>
          <div className="type-pills">
            {types
              .filter((entry) => entry.selected > 0)
              .map((entry) => (
                <span key={entry.qType} className="type-pill">
                  {entry.qType.toUpperCase()} <strong>{entry.selected}</strong>
                </span>
              ))}
          </div>
        </div>
      )}

      {plan && warnings.length > 0 && (
        <div className="warning-list" role="status" aria-live="polite">
          <h3>Before you start</h3>
          {warnings.map((warning, index) => (
            <p key={`${warning.kind}-${index}`}>⚠ {warningText(warning)}</p>
          ))}
        </div>
      )}

      {plan && warnings.length === 0 && plan.selectedCount > 0 && (
        <p className="preview-ok">✓ Full quota available in this scope.</p>
      )}

      {!plan && !loading && !error && (
        <p className="empty-note">
          Select a chapter and a valid question count to see the preview.
        </p>
      )}
    </aside>
  );
}
