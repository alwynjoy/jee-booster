import type { BuilderConfig, WeightMode } from "../lib/builders";
import {
  JEE_PHYSICS_WEIGHTS,
  distributeManualEvenly,
  manualCountTotal,
  normalizeWeights,
} from "../lib/builders";
import type { ChapterEntry } from "../lib/commands";

interface WeightageEditorProps {
  config: BuilderConfig;
  chapters: ChapterEntry[];
  onChange: (config: BuilderConfig) => void;
}

const MODES: Array<{ id: WeightMode; label: string }> = [
  { id: "jee", label: "JEE weightage" },
  { id: "equal", label: "Equal" },
  { id: "custom", label: "Custom" },
];

export function WeightageEditor({ config, chapters, onChange }: WeightageEditorProps) {
  const selected = chapters.filter((chapter) => config.chapters.includes(chapter.id));
  const normalized = normalizeWeights(
    Object.fromEntries(
      selected.map((chapter) => [
        chapter.id,
        config.weights[chapter.id] ?? JEE_PHYSICS_WEIGHTS[chapter.id] ?? 0,
      ]),
    ),
  );
  const modes =
    config.mode === "custom"
      ? [...MODES, { id: "manual" as WeightMode, label: "Manual counts" }]
      : MODES;

  const setWeight = (chapterId: string, value: number) => {
    onChange({
      ...config,
      weightMode: "custom",
      weights: { ...config.weights, [chapterId]: value },
    });
  };

  return (
    <section className="field-group" aria-labelledby="weightage-title">
      <div className="field-heading">
        <div>
          <h3 id="weightage-title">Chapter weightage</h3>
          <p className="muted">
            Quotas adjust automatically when a chapter has fewer questions available.
          </p>
        </div>
      </div>

      <div className="segmented" role="group" aria-label="Chapter weightage mode">
        {modes.map((mode) => (
          <button
            key={mode.id}
            type="button"
            className={config.weightMode === mode.id ? "active" : ""}
            aria-pressed={config.weightMode === mode.id}
            onClick={() => {
              if (mode.id === "manual") {
                const total = config.count;
                onChange({
                  ...config,
                  weightMode: "manual",
                  manualCounts: distributeManualEvenly(config.chapters, total),
                });
              } else {
                onChange({ ...config, weightMode: mode.id });
              }
            }}
          >
            {mode.label}
          </button>
        ))}
      </div>

      {config.weightMode === "custom" && (
        <div className="slider-list">
          {selected.map((chapter) => {
            const raw = config.weights[chapter.id] ?? 0;
            return (
              <label key={chapter.id} className="slider-row">
                <span className="slider-label">
                  <span>{chapter.name}</span>
                  <span className="slider-value">{normalized[chapter.id] ?? 0}%</span>
                </span>
                <input
                  type="range"
                  min={0}
                  max={100}
                  step={1}
                  value={raw}
                  aria-label={`${chapter.name} weight`}
                  onChange={(event) =>
                    setWeight(chapter.id, Number(event.target.value))
                  }
                />
              </label>
            );
          })}
          <p className="field-footnote">
            Sliders are normalised to 100% for the preview.
          </p>
        </div>
      )}

      {config.weightMode === "manual" && (
        <ManualAllocation config={config} chapters={selected} onChange={onChange} />
      )}

      {config.weightMode !== "custom" && config.weightMode !== "manual" && (
        <div className="weight-preview">
          {selected.slice(0, 6).map((chapter) => {
            const share =
              config.weightMode === "equal"
                ? Math.round(100 / Math.max(1, selected.length))
                : Math.round(
                    JEE_PHYSICS_WEIGHTS[chapter.id] && selected.length > 0
                      ? (JEE_PHYSICS_WEIGHTS[chapter.id] /
                          selected.reduce(
                            (sum, entry) => sum + (JEE_PHYSICS_WEIGHTS[entry.id] ?? 0),
                            0,
                          )) *
                          100
                      : 0,
                  );
            return (
              <div key={chapter.id} className="weight-preview-row">
                <span>{chapter.name}</span>
                <span className="weight-bar">
                  <span style={{ width: `${share}%` }} />
                </span>
                <strong>{share}%</strong>
              </div>
            );
          })}
          {selected.length > 6 && (
            <p className="field-footnote">
              +{selected.length - 6} more chapters in the preview.
            </p>
          )}
        </div>
      )}
    </section>
  );
}

function ManualAllocation({
  config,
  chapters,
  onChange,
}: {
  config: BuilderConfig;
  chapters: ChapterEntry[];
  onChange: (config: BuilderConfig) => void;
}) {
  const total = manualCountTotal(config);
  const setCount = (chapterId: string, count: number) => {
    onChange({
      ...config,
      manualCounts: {
        ...config.manualCounts,
        [chapterId]: Math.max(0, Math.floor(count)),
      },
    });
  };

  return (
    <div className="manual-allocation">
      <div className="manual-actions">
        <p>
          <strong>{total}</strong> questions allocated
        </p>
        <button
          type="button"
          className="btn btn-quiet btn-small"
          onClick={() =>
            onChange({
              ...config,
              manualCounts: distributeManualEvenly(config.chapters, config.count),
            })
          }
        >
          Distribute evenly
        </button>
        <button
          type="button"
          className="btn btn-quiet btn-small"
          onClick={() =>
            onChange({
              ...config,
              manualCounts: Object.fromEntries(config.chapters.map((id) => [id, 0])),
            })
          }
        >
          Clear
        </button>
      </div>
      <div className="manual-list">
        {chapters.map((chapter) => (
          <div key={chapter.id} className="manual-row">
            <span>{chapter.name}</span>
            <div className="stepper" aria-label={`${chapter.name} manual count`}>
              <button
                type="button"
                aria-label={`Decrease ${chapter.name}`}
                onClick={() =>
                  setCount(chapter.id, (config.manualCounts[chapter.id] ?? 0) - 1)
                }
              >
                −
              </button>
              <input
                type="number"
                min={0}
                max={200}
                value={config.manualCounts[chapter.id] ?? 0}
                aria-label={`${chapter.name} question count`}
                onChange={(event) => setCount(chapter.id, Number(event.target.value))}
              />
              <button
                type="button"
                aria-label={`Increase ${chapter.name}`}
                onClick={() =>
                  setCount(chapter.id, (config.manualCounts[chapter.id] ?? 0) + 1)
                }
              >
                +
              </button>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
