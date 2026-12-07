import { useEffect, useMemo, useState } from "react";
import type {
  ChapterEntry,
  CollectionEntry,
  CoverageProgress,
  MultiSelectionPlan,
  SelectionPlan,
  SubjectOverview,
} from "../lib/commands";
import {
  createMultiTest,
  createTest,
  getCoverageProgress,
  listChapters,
  listCollections,
  listRankChapters,
  listSubjects,
  previewMultiTest,
  previewTest,
} from "../lib/commands";
import type { BuilderConfig, BuilderMode, TypeMode } from "../lib/builders";
import {
  RANK_BOOSTER_CHAPTERS,
  defaultConfig,
  durationFor,
  estimatedDurationSec,
  normalizeWeights,
  selectionRequestFor,
  subjectSelectionRequestFor,
} from "../lib/builders";
import { JEE_MARKING, PRACTICE_MARKING } from "../lib/marking";
import { subjectCards, subjectName } from "../lib/subjects";
import { ChapterPicker } from "./ChapterPicker";
import { WeightageEditor } from "./WeightageEditor";
import { PreviewPanel } from "./PreviewPanel";

const MODE_INFO: Record<
  BuilderMode,
  { eyebrow: string; title: string; description: string }
> = {
  mini: {
    eyebrow: "Mini Mock",
    title: "A short full-syllabus test",
    description:
      "Ten questions across the whole syllabus, JEE chapter weightage and an 80/20 MCQ–numerical mix.",
  },
  chapter: {
    eyebrow: "Chapter-wise",
    title: "Focus on selected chapters",
    description:
      "Pick chapters, set the count and duration, and keep the no-repeat cycle scoped to this selection.",
  },
  custom: {
    eyebrow: "Custom",
    title: "Build the paper your way",
    description:
      "Collections, years, manual chapter counts and a custom marking scheme — with the same coverage guarantee.",
  },
  rank_booster: {
    eyebrow: "Rank Booster",
    title: "The separate 260-question mode",
    description:
      "Uses only the Rank Booster collection and its own 16-chapter taxonomy, with separate progress.",
  },
};

export function BuilderPage({ mode }: { mode: BuilderMode }) {
  const [chapters, setChapters] = useState<ChapterEntry[]>([]);
  const [collections, setCollections] = useState<CollectionEntry[]>([]);
  const [subjectList, setSubjectList] = useState<SubjectOverview[]>([]);
  const [customRankChapters, setCustomRankChapters] = useState<ChapterEntry[]>([]);
  const [config, setConfig] = useState<BuilderConfig | null>(null);
  const [plan, setPlan] = useState<SelectionPlan | null>(null);
  const [coverage, setCoverage] = useState<CoverageProgress | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [creating, setCreating] = useState(false);
  const [createError, setCreateError] = useState<string | null>(null);
  const info = MODE_INFO[mode];

  useEffect(() => {
    let active = true;
    const rankPromise =
      mode === "rank_booster"
        ? listRankChapters().catch(() => [] as ChapterEntry[])
        : Promise.resolve([] as ChapterEntry[]);
    Promise.all([listChapters(), listCollections(), listSubjects(), rankPromise])
      .then(([nextChapters, nextCollections, nextSubjects, nextRank]) => {
        if (!active) return;
        setChapters(nextChapters);
        setCollections(nextCollections);
        setSubjectList(nextSubjects);
        setCustomRankChapters(nextRank);
        const installed = nextSubjects
          .filter((subject) => subject.installed)
          .map((subject) => subject.id);
        const nextConfig = defaultConfig(
          mode,
          nextChapters,
          mode === "rank_booster" ? ["phy"] : installed,
        );
        if (mode === "mini" || mode === "chapter") {
          nextConfig.collections = nextCollections
            .filter((collection) => collection.kind !== "rank_booster")
            .map((collection) => collection.id);
        }
        if (mode === "rank_booster") {
          nextConfig.chapters = Array.from(
            new Set([...nextConfig.chapters, ...nextRank.map((chapter) => chapter.id)]),
          );
        }
        setConfig(nextConfig);
      })
      .catch((reason: unknown) => {
        if (!active) return;
        setError(reason instanceof Error ? reason.message : "Could not load chapters.");
        setLoading(false);
      });
    return () => {
      active = false;
    };
  }, [mode]);

  const activeChapters = useMemo(() => {
    if (mode !== "rank_booster") {
      return chapters.filter((chapter) =>
        (config?.subjects ?? ["phy"]).includes(chapter.subjectId),
      );
    }
    const byId = new Map(chapters.map((chapter) => [chapter.id, chapter]));
    const builtIn = RANK_BOOSTER_CHAPTERS.map((rank) => {
      const existing = byId.get(rank.id);
      return {
        id: rank.id,
        subjectId: "phy",
        name: rank.name,
        slug: rank.id.replace("phy:", ""),
        classLevel: null,
        sortOrder: 0,
        isRemoved: false,
        questionCount: existing?.questionCount ?? 0,
        testEligibleCount: existing?.testEligibleCount ?? 0,
        practiceEligibleCount: existing?.practiceEligibleCount ?? 0,
      };
    });
    const builtInIds = new Set(builtIn.map((chapter) => chapter.id));
    return [
      ...builtIn,
      ...customRankChapters.filter((chapter) => !builtInIds.has(chapter.id)),
    ];
  }, [chapters, config?.subjects, customRankChapters, mode]);

  useEffect(() => {
    if (!config) return;
    if (config.chapters.length === 0) {
      const emptyTimer = window.setTimeout(() => {
        setPlan(null);
        setCoverage(null);
        setLoading(false);
        setError("Select at least one chapter to build a preview.");
      }, 0);
      return () => window.clearTimeout(emptyTimer);
    }
    let active = true;
    const timer = window.setTimeout(() => {
      setLoading(true);
      const multi = config.subjects.length > 1;
      const request = selectionRequestFor(config);
      const preview = multi
        ? previewMultiTest(subjectSelectionRequestFor(config)).then(mergeMultiPlan)
        : previewTest(request);
      const coverage = multi
        ? Promise.all(
            config.subjects.map((subject) =>
              getCoverageProgress(
                request.mode,
                selectionRequestFor({ ...config, subjects: [subject] }).scope,
              ),
            ),
          ).then((entries) => mergeCoverage(entries, request.mode))
        : getCoverageProgress(request.mode, request.scope);
      Promise.all([preview, coverage])
        .then(([nextPlan, nextCoverage]) => {
          if (!active) return;
          setPlan(nextPlan);
          setCoverage(nextCoverage);
          setError(null);
        })
        .catch((reason: unknown) => {
          if (!active) return;
          setError(
            reason instanceof Error ? reason.message : "Could not build the preview.",
          );
          setPlan(null);
        })
        .finally(() => {
          if (active) setLoading(false);
        });
    }, 220);
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [config]);

  if (!config) {
    return (
      <section className="builder-page">
        <div className="builder-loading panel">
          <p className="eyebrow">{info.eyebrow}</p>
          <h1>{info.title}</h1>
          <p className="muted">
            {error ?? "Loading chapters and building the live preview…"}
          </p>
        </div>
      </section>
    );
  }

  const update = (patch: Partial<BuilderConfig>) =>
    setConfig((current) => (current ? { ...current, ...patch } : current));

  const setCount = (count: number) => {
    const safe = Math.max(1, Math.min(200, Math.floor(count) || 1));
    update({ count: safe });
  };

  const toggleSubject = (subjectId: string) => {
    const selected = config.subjects.includes(subjectId);
    const nextSubjects = selected
      ? config.subjects.filter((id) => id !== subjectId)
      : [...config.subjects, subjectId];
    if (nextSubjects.length === 0) return;
    const nextChapters = chapters
      .filter((chapter) => nextSubjects.includes(chapter.subjectId))
      .map((chapter) => chapter.id);
    update({
      subjects: nextSubjects,
      chapters: nextChapters,
      subjectWeights: normalizeWeights(
        Object.fromEntries(nextSubjects.map((id) => [id, 1])),
      ),
    });
  };

  const start = async () => {
    if (!plan || plan.selectedCount === 0) return;
    setCreating(true);
    setCreateError(null);
    try {
      const testConfig = {
        durationSec: durationFor(config),
        marking: config.marking === "jee" ? JEE_MARKING : PRACTICE_MARKING,
      };
      const attempt =
        config.subjects.length > 1
          ? await createMultiTest({
              selection: subjectSelectionRequestFor(config),
              config: testConfig,
            })
          : await createTest({
              selection: selectionRequestFor(config),
              config: testConfig,
            });
      window.location.hash = `#/test/${attempt.id}`;
    } catch (reason) {
      setCreateError(
        reason instanceof Error ? reason.message : "Could not create the test.",
      );
    } finally {
      setCreating(false);
    }
  };

  const years = Array.from(
    new Set(
      collections
        .map((collection) => collection.year)
        .filter((year): year is number => year !== null),
    ),
  ).sort((left, right) => right - left);
  const typeOptions = typeOptionsFor(mode);
  const createDisabled =
    creating ||
    !plan ||
    plan.selectedCount === 0 ||
    plan.warnings.some((warning) => warning.kind === "noEligible");

  return (
    <section className="builder-page">
      <header className="builder-header">
        <div>
          <p className="eyebrow">{info.eyebrow}</p>
          <h1>{info.title}</h1>
          <p className="builder-description">{info.description}</p>
        </div>
        <a className="btn btn-secondary" href="#/build">
          All modes
        </a>
      </header>

      <div className="builder-layout">
        <div className="builder-controls panel">
          <div className="builder-actions builder-actions-top">
            <button
              type="button"
              className="btn btn-primary"
              disabled={createDisabled}
              onClick={start}
            >
              {creating ? "Reserving questions…" : "Create test"}
            </button>
          </div>

          {createError && (
            <div className="alert" role="alert">
              {createError}
            </div>
          )}

          {mode !== "rank_booster" && (
            <section className="field-group" aria-labelledby="subjects-title">
              <div className="field-heading">
                <div>
                  <h3 id="subjects-title">Subjects</h3>
                  <p className="muted">
                    Choose one or more subjects. Questions are shared across selected
                    subjects before chapter weightage.
                  </p>
                </div>
              </div>
              <div className="subject-selector">
                {builderSubjects(subjectList).map((subject) => {
                  const selected = config.subjects.includes(subject.id);
                  return (
                    <button
                      key={subject.id}
                      type="button"
                      className={[
                        "subject-chip",
                        selected ? "selected" : "",
                        subject.installed ? "" : "disabled",
                      ]
                        .filter(Boolean)
                        .join(" ")}
                      disabled={!subject.installed}
                      aria-pressed={selected}
                      onClick={() => toggleSubject(subject.id)}
                    >
                      <span>{subject.name}</span>
                      <small>
                        {subject.installed
                          ? `${subject.questionCount.toLocaleString()} questions`
                          : "No content yet"}
                      </small>
                    </button>
                  );
                })}
              </div>
              {config.subjects.length > 1 && (
                <div className="subject-weights">
                  <p className="field-label">Subject weightage</p>
                  {config.subjects.map((subject) => {
                    const normalized = normalizeWeights(
                      Object.fromEntries(
                        config.subjects.map((id) => [
                          id,
                          config.subjectWeights[id] ?? 1,
                        ]),
                      ),
                    );
                    return (
                      <label key={subject} className="slider-row">
                        <span className="slider-label">
                          <span>{subjectName(subject, subjectList)}</span>
                          <span className="slider-value">
                            {normalized[subject] ?? 0}%
                          </span>
                        </span>
                        <input
                          type="range"
                          min={0}
                          max={100}
                          value={config.subjectWeights[subject] ?? 1}
                          aria-label={`${subjectName(subject, subjectList)} weight`}
                          onChange={(event) =>
                            update({
                              subjectWeights: {
                                ...config.subjectWeights,
                                [subject]: Number(event.target.value),
                              },
                            })
                          }
                        />
                      </label>
                    );
                  })}
                </div>
              )}
            </section>
          )}

          <section className="field-group" aria-labelledby="size-title">
            <div className="field-heading">
              <div>
                <h3 id="size-title">Size and timing</h3>
                <p className="muted">Auto timing uses 2.5 minutes per question.</p>
              </div>
            </div>
            <div className="input-grid">
              <label className="input-field">
                <span>Questions</span>
                <div className="stepper">
                  <button
                    type="button"
                    aria-label="Decrease question count"
                    onClick={() => setCount(config.count - 1)}
                  >
                    −
                  </button>
                  <input
                    type="number"
                    min={1}
                    max={200}
                    value={config.count}
                    aria-label="Question count"
                    onChange={(event) => setCount(Number(event.target.value))}
                  />
                  <button
                    type="button"
                    aria-label="Increase question count"
                    onClick={() => setCount(config.count + 1)}
                  >
                    +
                  </button>
                </div>
              </label>

              <label className="input-field">
                <span>Duration (minutes)</span>
                <input
                  type="number"
                  min={1}
                  max={240}
                  value={Math.round(
                    (config.autoDuration
                      ? estimatedDurationSec(config.count)
                      : config.durationSec) / 60,
                  )}
                  aria-label="Duration in minutes"
                  onChange={(event) =>
                    update({
                      autoDuration: false,
                      durationSec: Math.max(60, Number(event.target.value) * 60),
                    })
                  }
                />
              </label>
            </div>
            <label className="check-row">
              <input
                type="checkbox"
                checked={config.autoDuration}
                onChange={(event) => update({ autoDuration: event.target.checked })}
              />
              <span>Auto-calculate from question count</span>
            </label>
          </section>

          <ChapterPicker
            chapters={activeChapters}
            selected={config.chapters}
            onChange={(next) => update({ chapters: next })}
            title={mode === "rank_booster" ? "Rank Booster chapters" : "Chapter scope"}
            description={
              mode === "rank_booster"
                ? "The 16-chapter Rank Booster taxonomy. This cycle is independent from fresh yearly tests."
                : "Only questions from the selected chapters enter this scope."
            }
          />

          <WeightageEditor
            config={config}
            chapters={activeChapters}
            onChange={setConfig}
          />

          <section className="field-group" aria-labelledby="type-title">
            <div className="field-heading">
              <div>
                <h3 id="type-title">Question type</h3>
                <p className="muted">
                  Type quotas shift automatically if one type runs out.
                </p>
              </div>
            </div>
            <div className="segmented" role="group" aria-label="Question type mix">
              {typeOptions.map((option) => (
                <button
                  key={option.id}
                  type="button"
                  className={config.typeMode === option.id ? "active" : ""}
                  aria-pressed={config.typeMode === option.id}
                  onClick={() =>
                    update({
                      typeMode: option.id,
                      typeMix:
                        option.id === "custom"
                          ? config.typeMix
                          : { mcq: 0.8, numerical: 0.2, msq: 0 },
                    })
                  }
                >
                  {option.label}
                </button>
              ))}
            </div>
            {config.typeMode === "custom" && (
              <div className="type-sliders">
                {(["mcq", "numerical", "msq"] as const).map((type) => (
                  <label key={type} className="slider-row">
                    <span className="slider-label">
                      <span>{type.toUpperCase()}</span>
                      <span className="slider-value">
                        {Math.round(config.typeMix[type] * 100)}%
                      </span>
                    </span>
                    <input
                      type="range"
                      min={0}
                      max={100}
                      value={Math.round(config.typeMix[type] * 100)}
                      aria-label={`${type.toUpperCase()} share`}
                      onChange={(event) =>
                        update({
                          typeMix: {
                            ...config.typeMix,
                            [type]: Number(event.target.value) / 100,
                          },
                        })
                      }
                    />
                  </label>
                ))}
              </div>
            )}
          </section>

          {mode === "custom" && (
            <section className="field-group" aria-labelledby="scope-title">
              <div className="field-heading">
                <div>
                  <h3 id="scope-title">Collections and years</h3>
                  <p className="muted">
                    Leave empty to use every collection in the chapter scope.
                  </p>
                </div>
              </div>
              <div className="check-grid">
                {collections.map((collection) => (
                  <label key={collection.id} className="check-row">
                    <input
                      type="checkbox"
                      checked={config.collections.includes(collection.id)}
                      onChange={(event) =>
                        update({
                          collections: event.target.checked
                            ? [...config.collections, collection.id]
                            : config.collections.filter((id) => id !== collection.id),
                        })
                      }
                    />
                    <span>{collection.title}</span>
                    <span className="chapter-count">
                      {collection.testEligibleCount}
                    </span>
                  </label>
                ))}
              </div>
              <div className="year-row">
                <span className="field-label">Years</span>
                {years.map((year) => (
                  <label key={year} className="pill-check">
                    <input
                      type="checkbox"
                      checked={config.years.includes(year)}
                      onChange={(event) =>
                        update({
                          years: event.target.checked
                            ? [...config.years, year]
                            : config.years.filter((value) => value !== year),
                        })
                      }
                    />
                    <span>{year}</span>
                  </label>
                ))}
              </div>
              <label className="check-row">
                <input
                  type="checkbox"
                  checked={config.includeRemoved}
                  onChange={(event) => update({ includeRemoved: event.target.checked })}
                />
                <span>Include removed-topic questions</span>
              </label>
            </section>
          )}

          <section className="field-group" aria-labelledby="marking-title">
            <div className="field-heading">
              <div>
                <h3 id="marking-title">Marking</h3>
                <p className="muted">The marking scheme is stored with the attempt.</p>
              </div>
            </div>
            <div className="segmented" role="group" aria-label="Marking scheme">
              <button
                type="button"
                className={config.marking === "jee" ? "active" : ""}
                aria-pressed={config.marking === "jee"}
                onClick={() => update({ marking: "jee" })}
              >
                JEE (+4 / −1)
              </button>
              <button
                type="button"
                className={config.marking === "practice" ? "active" : ""}
                aria-pressed={config.marking === "practice"}
                onClick={() => update({ marking: "practice" })}
              >
                No negative
              </button>
            </div>
          </section>

          <div className="builder-actions">
            <p className="muted">The actual paper uses the live preview above.</p>
            <button
              type="button"
              className="btn btn-primary btn-large"
              disabled={createDisabled}
              onClick={start}
            >
              {creating ? "Reserving questions…" : "Create test"}
            </button>
          </div>
        </div>

        <PreviewPanel
          plan={plan}
          coverage={coverage}
          config={config}
          loading={loading}
          error={error}
        />
      </div>
    </section>
  );
}

function builderSubjects(subjects: SubjectOverview[]) {
  return subjectCards(subjects).map((subject) => ({
    id: subject.id,
    name: subject.name,
    installed: subject.installed,
    questionCount: subject.questionCount,
  }));
}

function mergeMultiPlan(multi: MultiSelectionPlan): SelectionPlan {
  const typeTotals = new Map<string, { available: number; selected: number }>();
  for (const subject of multi.subjects) {
    for (const entry of subject.types) {
      const current = typeTotals.get(entry.qType) ?? {
        available: 0,
        selected: 0,
      };
      current.available += entry.available;
      current.selected += entry.selected;
      typeTotals.set(entry.qType, current);
    }
  }
  return {
    mode: multi.mode,
    requested: multi.requested,
    selectedCount: multi.selectedCount,
    eligible: multi.subjects.reduce((sum, subject) => sum + subject.eligible, 0),
    candidatePool: multi.subjects.reduce(
      (sum, subject) => sum + subject.candidatePool,
      0,
    ),
    minCycle:
      multi.subjects.length === 0
        ? 0
        : Math.min(...multi.subjects.map((subject) => subject.minCycle)),
    chapters: multi.subjects.flatMap((subject) => subject.chapters),
    types: [...typeTotals.entries()].map(([qType, totals]) => ({
      qType: qType as SelectionPlan["types"][number]["qType"],
      ...totals,
    })),
    warnings: multi.warnings,
    questions: multi.questions,
  };
}

function mergeCoverage(
  entries: CoverageProgress[],
  mode: CoverageProgress["mode"],
): CoverageProgress {
  const total = entries.reduce((sum, entry) => sum + entry.total, 0);
  const seen = entries.reduce((sum, entry) => sum + entry.seen, 0);
  return {
    mode,
    total,
    seen,
    unseen: total - seen,
    percent: total === 0 ? 0 : (seen / total) * 100,
    minCycle:
      entries.length === 0 ? 0 : Math.min(...entries.map((entry) => entry.minCycle)),
    maxCycle:
      entries.length === 0 ? 0 : Math.max(...entries.map((entry) => entry.maxCycle)),
    chapters: entries.flatMap((entry) => entry.chapters),
  };
}

function typeOptionsFor(mode: BuilderMode): Array<{ id: TypeMode; label: string }> {
  if (mode === "rank_booster") {
    return [
      { id: "custom", label: "Rank mix" },
      { id: "jee", label: "JEE mix" },
      { id: "mcq", label: "MCQ only" },
      { id: "numerical", label: "Numerical only" },
      { id: "msq", label: "MSQ only" },
    ];
  }
  if (mode === "custom") {
    return [
      { id: "jee", label: "JEE mix" },
      { id: "mcq", label: "MCQ only" },
      { id: "numerical", label: "Numerical only" },
      { id: "custom", label: "Custom" },
    ];
  }
  return [
    { id: "jee", label: "JEE mix" },
    { id: "mcq", label: "MCQ only" },
    { id: "numerical", label: "Numerical only" },
  ];
}
