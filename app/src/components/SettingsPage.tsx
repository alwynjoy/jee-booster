import { useCallback, useEffect, useState } from "react";
import type {
  AppPaths,
  CoverageProgress,
  CustomImportPreview,
  Meta,
  Mode,
  Scope,
  SettingsSnapshot,
} from "../lib/commands";
import { open } from "@tauri-apps/plugin-dialog";
import {
  getCoverageProgress,
  getSettings,
  importCustomQuestions,
  previewCustomImport,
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
}: {
  paths: AppPaths | null;
  meta: Meta | null;
  error: string | null;
}) {
  const [settings, setSettings] = useState<SettingsSnapshot | null>(null);
  const [coverage, setCoverage] = useState<Record<string, CoverageProgress | null>>({});
  const [message, setMessage] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [pendingReset, setPendingReset] = useState<(typeof MODES)[number] | null>(null);
  const [importPath, setImportPath] = useState("");
  const [importPreview, setImportPreview] = useState<CustomImportPreview | null>(null);
  const [importStatus, setImportStatus] = useState<string | null>(null);
  const [importing, setImporting] = useState(false);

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

  const browseImportFile = async () => {
    try {
      const selected = await open({
        multiple: false,
        directory: false,
        filters: [
          {
            name: "Question files",
            extensions: ["json", "jsonl", "csv"],
          },
        ],
      });
      if (typeof selected === "string") {
        setImportPath(selected);
        setImportPreview(null);
        setImportStatus(null);
      }
    } catch (reason) {
      setImportStatus(
        reason instanceof Error ? reason.message : "Could not open the file picker.",
      );
    }
  };

  const validateImport = async () => {
    setImporting(true);
    setImportStatus(null);
    setImportPreview(null);
    try {
      const preview = await previewCustomImport(importPath);
      setImportPreview(preview);
      setImportStatus(
        preview.errorCount === 0
          ? `${preview.validCount} row(s) ready${preview.duplicateCount ? `, ${preview.duplicateCount} duplicate(s) will be skipped` : ""}.`
          : `${preview.errorCount} row(s) need attention.`,
      );
    } catch (reason) {
      setImportStatus(
        reason instanceof Error ? reason.message : "Could not validate the file.",
      );
    } finally {
      setImporting(false);
    }
  };

  const runImport = async () => {
    if (!importPreview || importPreview.errorCount > 0) return;
    setImporting(true);
    try {
      const result = await importCustomQuestions(importPath);
      setImportStatus(
        `Imported ${result.imported} question(s); skipped ${result.skippedDuplicates} duplicate(s).`,
      );
      setImportPreview(null);
    } catch (reason) {
      setImportStatus(
        reason instanceof Error ? reason.message : "Could not import questions.",
      );
    } finally {
      setImporting(false);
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
              <h2>Application data</h2>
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

        <section className="panel settings-panel import-panel">
          <div className="panel-heading">
            <div>
              <p className="eyebrow">My Questions</p>
              <h2>Import questions</h2>
            </div>
          </div>
          <p className="muted">
            Import JSON, JSONL or CSV. Every row must contain at least one explicit mode
            tag: mini, chapter, custom, rank_booster or practice.
          </p>
          <label className="input-field">
            <span>Question file</span>
            <div className="file-picker-row">
              <input
                type="text"
                value={importPath}
                placeholder={paths?.dataDir ? `${paths.dataDir}/questions.json` : ""}
                onChange={(event) => {
                  setImportPath(event.target.value);
                  setImportPreview(null);
                  setImportStatus(null);
                }}
              />
              <button
                type="button"
                className="btn btn-secondary btn-small"
                onClick={() => void browseImportFile()}
              >
                Browse…
              </button>
            </div>
          </label>
          <div className="inline-actions">
            <button
              type="button"
              className="btn btn-secondary btn-small"
              disabled={importing || !importPath.trim()}
              onClick={() => void validateImport()}
            >
              Validate
            </button>
            <button
              type="button"
              className="btn btn-primary btn-small"
              disabled={
                importing ||
                !importPreview ||
                importPreview.errorCount > 0 ||
                importPreview.validCount === 0
              }
              onClick={() => void runImport()}
            >
              {importing ? "Importing…" : "Import"}
            </button>
          </div>
          {importStatus && (
            <p className="success-note" role="status">
              {importStatus}
            </p>
          )}
          {importPreview && (
            <div className="import-preview">
              <div className="import-summary">
                <span>{importPreview.validCount} valid</span>
                <span>{importPreview.errorCount} errors</span>
                <span>{importPreview.duplicateCount} duplicates</span>
              </div>
              <div className="import-rows">
                {importPreview.rows.map((row) => (
                  <div
                    key={row.row}
                    className={
                      row.errors.length > 0
                        ? "import-row invalid"
                        : row.duplicate
                          ? "import-row duplicate"
                          : "import-row"
                    }
                  >
                    <div>
                      <strong>
                        Row {row.row} · {row.subject} · {row.chapter}
                      </strong>
                      <div className="badge-row">
                        {row.modes.map((mode) => (
                          <span key={mode} className="soft-badge">
                            {mode.replace("_", " ")}
                          </span>
                        ))}
                        {row.duplicate && (
                          <span className="soft-badge warn">Duplicate</span>
                        )}
                      </div>
                    </div>
                    {row.errors.length > 0 && (
                      <ul className="import-errors">
                        {row.errors.map((error) => (
                          <li key={error}>{error}</li>
                        ))}
                      </ul>
                    )}
                  </div>
                ))}
              </div>
            </div>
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
