import { useCallback, useEffect, useState } from "react";
import type {
  AppPaths,
  ContentPackPreview,
  CoverageProgress,
  Meta,
  Mode,
  Scope,
  SettingsSnapshot,
} from "../lib/commands";
import { open } from "@tauri-apps/plugin-dialog";
import {
  getCoverageProgress,
  getSettings,
  importContentPack,
  previewContentPack,
  resetCoverage,
} from "../lib/commands";

const BASE_SCOPE: Scope = {
  subjectId: "phy",
  chapters: [],
  collections: [],
  years: [],
  types: [],
  includeRemoved: false,
  excludeQuestionIds: [],
};

const MODES: Array<{ mode: Mode; label: string; scope: Scope }> = [
  { mode: "mini", label: "Mini Mock", scope: BASE_SCOPE },
  { mode: "chapter", label: "Chapter-wise", scope: BASE_SCOPE },
  { mode: "custom", label: "Custom", scope: BASE_SCOPE },
  {
    mode: "rank_booster",
    label: "Rank Booster",
    scope: { ...BASE_SCOPE, collections: ["phy:c11"] },
  },
  { mode: "practice", label: "Practice", scope: BASE_SCOPE },
];

export function SettingsPage({
  paths,
  meta,
  error,
  onContentChanged,
}: {
  paths: AppPaths | null;
  meta: Meta | null;
  error: string | null;
  onContentChanged: () => void;
}) {
  const [settings, setSettings] = useState<SettingsSnapshot | null>(null);
  const [coverage, setCoverage] = useState<Record<string, CoverageProgress | null>>({});
  const [message, setMessage] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [pendingReset, setPendingReset] = useState<(typeof MODES)[number] | null>(null);
  const [packPath, setPackPath] = useState("");
  const [packPreview, setPackPreview] = useState<ContentPackPreview | null>(null);
  const [packStatus, setPackStatus] = useState<string | null>(null);
  const [packBusy, setPackBusy] = useState(false);

  const loadCoverage = useCallback(() => {
    Promise.all(
      MODES.map(async (entry) => {
        try {
          return [entry.mode, await getCoverageProgress(entry.mode, entry.scope)];
        } catch {
          return [entry.mode, null];
        }
      }),
    ).then((entries) => {
      setCoverage(Object.fromEntries(entries));
    });
  }, []);

  useEffect(() => {
    getSettings()
      .then(setSettings)
      .catch(() => setSettings(null));
    loadCoverage();
  }, [loadCoverage]);

  const reset = async () => {
    if (!pendingReset) return;
    setBusy(true);
    try {
      const advanced = await resetCoverage(pendingReset.mode, pendingReset.scope);
      const next = await getCoverageProgress(pendingReset.mode, pendingReset.scope);
      setCoverage((current) => ({
        ...current,
        [pendingReset.mode]: next,
      }));
      setMessage(
        advanced === 0
          ? `${pendingReset.label} has no seen questions to reset yet. Current pass ${next.maxCycle}.`
          : `${pendingReset.label}: advanced ${advanced} question${advanced === 1 ? "" : "s"} to the next pass (pass ${next.maxCycle}).`,
      );
      setPendingReset(null);
      loadCoverage();
    } catch (reason) {
      setMessage(
        reason instanceof Error ? reason.message : "Could not reset coverage.",
      );
    } finally {
      setBusy(false);
    }
  };

  const browsePackFile = async () => {
    try {
      const selected = await open({
        multiple: false,
        directory: false,
        filters: [
          {
            name: "Content packs",
            extensions: ["jeepack"],
          },
        ],
      });
      if (typeof selected === "string") {
        setPackPath(selected);
        setPackPreview(null);
        setPackStatus(null);
      }
    } catch (reason) {
      setPackStatus(
        reason instanceof Error ? reason.message : "Could not open the file picker.",
      );
    }
  };

  const validatePack = async () => {
    setPackBusy(true);
    setPackStatus(null);
    setPackPreview(null);
    try {
      const preview = await previewContentPack(packPath);
      setPackPreview(preview);
      setPackStatus(
        `${preview.questions.toLocaleString()} question(s): ${preview.newQuestions.toLocaleString()} new, ${preview.updatedQuestions.toLocaleString()} updated, ${preview.unchangedQuestions.toLocaleString()} unchanged, ${preview.retiredQuestions.toLocaleString()} retired.`,
      );
    } catch (reason) {
      setPackStatus(
        reason instanceof Error
          ? reason.message
          : "Could not validate the content pack.",
      );
    } finally {
      setPackBusy(false);
    }
  };

  const runPackImport = async () => {
    if (!packPreview) return;
    setPackBusy(true);
    try {
      const result = await importContentPack(packPath);
      setPackStatus(
        `Imported ${result.packId} v${result.version}: ${result.newQuestions.toLocaleString()} new, ${result.updatedQuestions.toLocaleString()} updated, ${result.retiredQuestions.toLocaleString()} retired, ${result.assets.toLocaleString()} asset(s).`,
      );
      setPackPreview(null);
      onContentChanged();
    } catch (reason) {
      setPackStatus(
        reason instanceof Error ? reason.message : "Could not import the content pack.",
      );
    } finally {
      setPackBusy(false);
    }
  };

  return (
    <section className="settings-page">
      <header className="builder-header">
        <div>
          <p className="eyebrow">Settings</p>
          <h1>Local data and coverage</h1>
          <p className="builder-description">
            Everything stays on this machine. Coverage resets preserve history and are
            isolated per mode.
          </p>
        </div>
      </header>

      {propsError(error)}

      <div className="settings-grid">
        <section className="panel settings-panel">
          <div className="panel-heading">
            <div>
              <p className="eyebrow">Storage</p>
              <h2>Storage & content</h2>
            </div>
            <span className="status-chip ready">Local only</span>
          </div>
          <dl className="detail-list">
            <div>
              <dt>Questions</dt>
              <dd>{meta?.questionCount.toLocaleString() ?? "—"}</dd>
            </div>
            <div>
              <dt>Data directory</dt>
              <dd>
                <code>{paths?.dataDir ?? "—"}</code>
              </dd>
            </div>
          </dl>
          {settings && Object.keys(settings.settings).length > 0 && (
            <div className="settings-values">
              <h3>Saved preferences</h3>
              {Object.entries(settings.settings).map(([key, value]) => (
                <div key={key}>
                  <code>{key}</code>
                  <span>{value}</span>
                </div>
              ))}
            </div>
          )}
          <p className="field-footnote">
            Progress backup is available from the History screen.
          </p>

          <div className="panel-section">
            <div className="panel-heading">
              <div>
                <p className="eyebrow">Content pack</p>
                <h3>Import content</h3>
              </div>
            </div>
            <p className="muted">
              Install a `.jeepack` pack to add questions and figures. Matching question
              IDs are updated, removed IDs are retired, and your progress is kept.
            </p>
            <label className="input-field">
              <span>Content pack file</span>
              <div className="file-picker-row">
                <input
                  type="text"
                  value={packPath}
                  placeholder="Choose a .jeepack file"
                  onChange={(event) => {
                    setPackPath(event.target.value);
                    setPackPreview(null);
                    setPackStatus(null);
                  }}
                />
                <button
                  type="button"
                  className="btn btn-secondary btn-small"
                  onClick={() => void browsePackFile()}
                >
                  Browse…
                </button>
              </div>
            </label>
            <div className="inline-actions">
              <button
                type="button"
                className="btn btn-secondary btn-small"
                disabled={packBusy || !packPath.trim()}
                onClick={() => void validatePack()}
              >
                Validate
              </button>
              <button
                type="button"
                className="btn btn-primary btn-small"
                disabled={packBusy || !packPreview || packPreview.questions === 0}
                onClick={() => void runPackImport()}
              >
                {packBusy ? "Importing…" : "Import"}
              </button>
            </div>
            {packStatus && (
              <p className="success-note" role="status">
                {packStatus}
              </p>
            )}
            {packPreview && (
              <div className="import-preview">
                <div className="import-summary">
                  <span>{packPreview.questions.toLocaleString()} questions</span>
                  <span>{packPreview.newQuestions.toLocaleString()} new</span>
                  <span>{packPreview.updatedQuestions.toLocaleString()} updated</span>
                  <span>
                    {packPreview.unchangedQuestions.toLocaleString()} unchanged
                  </span>
                  <span>{packPreview.retiredQuestions.toLocaleString()} retired</span>
                  <span>{packPreview.assets.toLocaleString()} assets</span>
                </div>
                <p className="field-footnote">
                  Pack {packPreview.packId} · v{packPreview.version} ·{" "}
                  {packPreview.testEligible.toLocaleString()} test-eligible ·{" "}
                  {packPreview.duplicates.toLocaleString()} duplicates ·{" "}
                  {packPreview.needsReview.toLocaleString()} need review
                </p>
              </div>
            )}
          </div>

          <p className="field-footnote">
            Physics question bank curated by Eduniti — Mohit Goenka Sir.
          </p>
        </section>

        <section className="panel settings-panel">
          <div className="panel-heading">
            <div>
              <p className="eyebrow">Coverage</p>
              <h2>Coverage reset</h2>
            </div>
          </div>
          <p className="muted">
            Start a new coverage pass for a mode without deleting answers or attempt
            history.
          </p>
          <div className="coverage-reset-list">
            {MODES.map((entry) => {
              const data = coverage[entry.mode];
              return (
                <div key={entry.mode} className="coverage-reset-row">
                  <div>
                    <strong>{entry.label}</strong>
                    <small>
                      {data
                        ? `${data.seen.toLocaleString()} seen · ${data.unseen.toLocaleString()} unseen · pass ${data.maxCycle}`
                        : "Coverage unavailable"}
                    </small>
                  </div>
                  <div className="coverage-reset-actions">
                    <span>{data ? `${data.percent.toFixed(0)}%` : "—"}</span>
                    <button
                      type="button"
                      className="btn btn-quiet btn-small"
                      disabled={busy || !data}
                      onClick={() => setPendingReset(entry)}
                    >
                      Reset
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
          {message && (
            <p className="success-note" role="status">
              {message}
            </p>
          )}
        </section>
      </div>

      {pendingReset && (
        <div className="modal-backdrop" onClick={() => !busy && setPendingReset(null)}>
          <div
            className="question-modal submit-modal"
            role="dialog"
            aria-modal="true"
            aria-labelledby="reset-title"
            onClick={(event) => event.stopPropagation()}
          >
            <div className="modal-head">
              <div>
                <p className="eyebrow">Coverage reset</p>
                <h2 id="reset-title">Reset {pendingReset.label} coverage?</h2>
              </div>
              <button
                type="button"
                className="modal-close"
                aria-label="Close reset dialog"
                disabled={busy}
                onClick={() => setPendingReset(null)}
              >
                ×
              </button>
            </div>
            <p>
              Existing answers and attempt history are kept. The next selection starts a
              new coverage pass for this mode.
            </p>
            <div className="modal-actions">
              <button
                type="button"
                className="btn btn-secondary"
                disabled={busy}
                onClick={() => setPendingReset(null)}
              >
                Cancel
              </button>
              <button
                type="button"
                className="btn btn-primary"
                disabled={busy}
                onClick={() => void reset()}
              >
                {busy ? "Resetting…" : "Reset coverage"}
              </button>
            </div>
          </div>
        </div>
      )}
    </section>
  );
}

function propsError(error: string | null) {
  if (!error) return null;
  return (
    <div className="alert" role="alert">
      {error}
    </div>
  );
}
