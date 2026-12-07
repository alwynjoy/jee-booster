import { useEffect, useState } from "react";
import type { CoverageProgress, Mode, Scope } from "../lib/commands";
import { getCoverageProgress } from "../lib/commands";

const BASE_SCOPE: Scope = {
  subjectId: "phy",
  chapters: [],
  collections: [],
  years: [],
  types: [],
  includeRemoved: false,
  excludeQuestionIds: [],
};

const MODES: Array<{ mode: Mode; label: string; href: string; scope: Scope }> = [
  { mode: "mini", label: "Mini Mock", href: "#/build/mini", scope: BASE_SCOPE },
  {
    mode: "chapter",
    label: "Chapter-wise",
    href: "#/build/chapter",
    scope: BASE_SCOPE,
  },
  { mode: "custom", label: "Custom", href: "#/build/custom", scope: BASE_SCOPE },
  {
    mode: "rank_booster",
    label: "Rank Booster",
    href: "#/build/rank",
    scope: { ...BASE_SCOPE, collections: ["phy:c11"] },
  },
];

export function CoverageOverview() {
  const [progress, setProgress] = useState<
    Array<{ mode: Mode; label: string; href: string; data: CoverageProgress | null }>
  >(MODES.map((entry) => ({ ...entry, data: null })));
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    let active = true;
    Promise.all(
      MODES.map(async (entry) => {
        try {
          return await getCoverageProgress(entry.mode, entry.scope);
        } catch {
          return null;
        }
      }),
    ).then((results) => {
      if (!active) return;
      setProgress(MODES.map((entry, index) => ({ ...entry, data: results[index] })));
      setFailed(results.every((result) => result === null));
    });
    return () => {
      active = false;
    };
  }, []);

  return (
    <section className="panel coverage-overview" aria-labelledby="coverage-title">
      <div className="panel-heading">
        <div>
          <p className="eyebrow">No-repeat coverage</p>
          <h2 id="coverage-title">Progress by mode</h2>
        </div>
        <a className="btn btn-quiet btn-small" href="#/settings">
          Manage
        </a>
      </div>
      {failed ? (
        <p className="muted">Coverage is available inside the desktop app.</p>
      ) : (
        <div className="coverage-mode-grid">
          {progress.map((entry) => (
            <a key={entry.mode} className="coverage-mode-card" href={entry.href}>
              <span>{entry.label}</span>
              <strong>{entry.data ? `${entry.data.percent.toFixed(0)}%` : "—"}</strong>
              <span className="progress-track" aria-hidden="true">
                <span style={{ width: `${entry.data?.percent ?? 0}%` }} />
              </span>
              <small>
                {entry.data
                  ? `${entry.data.seen.toLocaleString()} seen · ${entry.data.unseen.toLocaleString()} unseen`
                  : "Loading coverage…"}
              </small>
            </a>
          ))}
        </div>
      )}
    </section>
  );
}
