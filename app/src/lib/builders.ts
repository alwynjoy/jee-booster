import type {
  ChapterAllocation,
  ChapterCount,
  ChapterEntry,
  ChapterWeight,
  Mode,
  SelectionRequest,
  TypeMix,
} from "./commands";

export type BuilderMode = "mini" | "chapter" | "custom" | "rank_booster";
export type WeightMode = "jee" | "equal" | "custom" | "manual";
export type TypeMode = "jee" | "mcq" | "numerical" | "msq" | "custom";
export type MarkingMode = "jee" | "practice";

export interface BuilderConfig {
  mode: BuilderMode;
  subjects: string[];
  subjectWeights: Record<string, number>;
  count: number;
  durationSec: number;
  autoDuration: boolean;
  chapters: string[];
  collections: string[];
  years: number[];
  includeRemoved: boolean;
  weightMode: WeightMode;
  weights: Record<string, number>;
  manualCounts: Record<string, number>;
  typeMode: TypeMode;
  typeMix: TypeMix;
  marking: MarkingMode;
  seed: number;
}

export const JEE_PHYSICS_WEIGHTS: Record<string, number> = {
  "phy:modern-physics": 8.0,
  "phy:ray-optics": 6.0,
  "phy:current": 5.8,
  "phy:electrostatics": 5.6,
  "phy:magnetism": 5.6,
  "phy:rotational-motion": 5.0,
  "phy:units": 4.4,
  "phy:ktg": 4.3,
  "phy:emi": 4.3,
  "phy:capacitors": 4.1,
  "phy:kinematics": 4.1,
  "phy:semiconductors": 3.8,
  "phy:wave-optics": 3.7,
  "phy:fluids": 3.7,
  "phy:work-power-energy": 3.3,
  "phy:gravitation": 3.3,
  "phy:shm": 3.3,
  "phy:waves": 3.1,
  "phy:laws-of-motion": 2.7,
  "phy:com-collision": 2.7,
  "phy:ac": 2.7,
  "phy:em-waves": 2.7,
  "phy:thermal": 2.6,
  "phy:solids": 2.2,
  "phy:experimental-skills": 3.0,
};

export interface RankChapter {
  id: string;
  name: string;
}

export const RANK_BOOSTER_CHAPTERS: RankChapter[] = [
  { id: "phy:kinematics", name: "Kinematics" },
  { id: "phy:laws-of-motion", name: "Laws of Motion" },
  { id: "phy:wpe-com-collision", name: "WEP, COM & Collision" },
  { id: "phy:rotational-motion", name: "Rotational Motion" },
  { id: "phy:gravitation", name: "Gravitation" },
  { id: "phy:solids-fluids", name: "Solids & Fluids" },
  { id: "phy:shm-waves", name: "SHM & Wave Motion" },
  { id: "phy:thermal", name: "Thermal Properties & Heat Transfer" },
  { id: "phy:ktg", name: "KTG & Thermodynamics" },
  { id: "phy:electrostatics", name: "Electrostatics" },
  { id: "phy:capacitors", name: "Capacitors" },
  { id: "phy:current", name: "Current Electricity" },
  { id: "phy:magnetism", name: "Moving Charges & MEC" },
  { id: "phy:ray-optics", name: "Ray Optics" },
  { id: "phy:modern-1", name: "Modern Physics Part 1" },
  { id: "phy:modern-2", name: "Modern Physics Part 2" },
];

const CLASS_11 = new Set([
  "phy:units",
  "phy:kinematics",
  "phy:laws-of-motion",
  "phy:work-power-energy",
  "phy:com-collision",
  "phy:rotational-motion",
  "phy:gravitation",
  "phy:solids",
  "phy:fluids",
  "phy:shm",
  "phy:thermal",
  "phy:ktg",
  "phy:waves",
  "phy:wpe-com-collision",
  "phy:solids-fluids",
  "phy:shm-waves",
]);

export function chapterGroup(chapterId: string): "Class 11" | "Class 12" | "Other" {
  if (CLASS_11.has(chapterId)) return "Class 11";
  if (chapterId.startsWith("phy:")) return "Class 12";
  return "Other";
}

export function groupChapters(
  chapters: ChapterEntry[],
): Array<{ label: string; items: ChapterEntry[] }> {
  const groups = new Map<string, ChapterEntry[]>();
  for (const chapter of chapters) {
    const label = chapterGroup(chapter.id);
    groups.set(label, [...(groups.get(label) ?? []), chapter]);
  }
  return ["Class 11", "Class 12", "Other"]
    .filter((label) => groups.has(label))
    .map((label) => ({ label, items: groups.get(label) ?? [] }));
}

export function estimatedDurationSec(count: number): number {
  return count * 150;
}

export function defaultConfig(
  mode: BuilderMode,
  allChapters: ChapterEntry[] = [],
  installedSubjects: string[] = ["phy"],
): BuilderConfig {
  const available = allChapters.filter((chapter) => !chapter.isRemoved);
  const allIds = available.map((chapter) => chapter.id);
  const weights = { ...JEE_PHYSICS_WEIGHTS };

  if (mode === "rank_booster") {
    return {
      mode,
      subjects: ["phy"],
      subjectWeights: { phy: 1 },
      count: 10,
      durationSec: 1500,
      autoDuration: true,
      chapters: RANK_BOOSTER_CHAPTERS.map((chapter) => chapter.id),
      collections: ["phy:c11"],
      years: [],
      includeRemoved: false,
      weightMode: "equal",
      weights: Object.fromEntries(
        RANK_BOOSTER_CHAPTERS.map((chapter) => [chapter.id, 100 / 16]),
      ),
      manualCounts: Object.fromEntries(
        RANK_BOOSTER_CHAPTERS.map((chapter) => [chapter.id, 0]),
      ),
      typeMode: "custom",
      typeMix: { mcq: 0.7, numerical: 0.2, msq: 0.1 },
      marking: "jee",
      seed: 7,
    };
  }

  const subjects = installedSubjects.length > 0 ? installedSubjects : ["phy"];
  return {
    mode,
    subjects,
    subjectWeights: Object.fromEntries(subjects.map((subject) => [subject, 1])),
    count: 10,
    durationSec: 1500,
    autoDuration: true,
    chapters: allIds,
    collections: [],
    years: [],
    includeRemoved: false,
    weightMode: "jee",
    weights,
    manualCounts: Object.fromEntries(allIds.map((chapter) => [chapter, 0])),
    typeMode: mode === "mini" ? "jee" : "jee",
    typeMix: { mcq: 0.8, numerical: 0.2, msq: 0 },
    marking: "jee",
    seed: 7,
  };
}

/** Normalise positive weights to integer percentages that sum to 100. */
export function normalizeWeights(
  entries: Record<string, number>,
): Record<string, number> {
  const keys = Object.keys(entries);
  if (keys.length === 0) return {};
  const positive = keys.filter(
    (key) => Number.isFinite(entries[key]) && entries[key] > 0,
  );
  const result: Record<string, number> = Object.fromEntries(
    keys.map((key) => [key, 0]),
  );
  if (positive.length === 0) {
    const share = 100 / keys.length;
    for (const key of keys) result[key] = share;
    return result;
  }

  const total = positive.reduce((sum, key) => sum + entries[key], 0);
  const fractions: Array<{ key: string; fraction: number }> = [];
  let assigned = 0;
  for (const key of positive) {
    const raw = (entries[key] / total) * 100;
    const floor = Math.floor(raw);
    result[key] = floor;
    assigned += floor;
    fractions.push({ key, fraction: raw - floor });
  }
  fractions.sort(
    (left, right) =>
      right.fraction - left.fraction || left.key.localeCompare(right.key),
  );
  for (let index = 0; index < 100 - assigned; index += 1) {
    const key = fractions[index % fractions.length].key;
    result[key] += 1;
  }
  return result;
}

export function weightsForChapters(
  chapters: string[],
  source: Record<string, number> = JEE_PHYSICS_WEIGHTS,
): Record<string, number> {
  const keys = chapters.length > 0 ? chapters : Object.keys(source);
  const selected: Record<string, number> = {};
  for (const key of keys) selected[key] = source[key] ?? 0;
  return normalizeWeights(selected);
}

export function manualCountTotal(config: BuilderConfig): number {
  return Object.values(config.manualCounts).reduce(
    (sum, count) => sum + Math.max(0, Math.floor(count)),
    0,
  );
}

export function distributeManualEvenly(
  chapters: string[],
  count: number,
): Record<string, number> {
  if (chapters.length === 0) return {};
  const base = Math.floor(count / chapters.length);
  const remainder = count - base * chapters.length;
  return Object.fromEntries(
    chapters.map((chapter, index) => [chapter, base + (index < remainder ? 1 : 0)]),
  );
}

export function allocationFor(config: BuilderConfig): ChapterAllocation {
  const chapters =
    config.chapters.length > 0 ? config.chapters : Object.keys(config.weights);
  switch (config.weightMode) {
    case "equal":
      return "equal";
    case "manual": {
      const counts: ChapterCount[] = chapters.map((chapterId) => ({
        chapterId,
        count: Math.max(0, Math.floor(config.manualCounts[chapterId] ?? 0)),
      }));
      return { manual: counts };
    }
    case "custom": {
      const selected: Record<string, number> = {};
      for (const chapter of chapters) {
        selected[chapter] = config.weights[chapter] ?? 0;
      }
      const normalized = normalizeWeights(selected);
      const weights: ChapterWeight[] = Object.entries(normalized)
        .filter(([, weight]) => weight > 0)
        .map(([chapterId, weight]) => ({ chapterId, weight }));
      return { weighted: weights };
    }
    case "jee":
    default: {
      const normalized = weightsForChapters(chapters);
      const weights: ChapterWeight[] = Object.entries(normalized)
        .filter(([, weight]) => weight > 0)
        .map(([chapterId, weight]) => ({ chapterId, weight }));
      return { weighted: weights };
    }
  }
}

export function typeMixFor(config: BuilderConfig): TypeMix | null {
  switch (config.typeMode) {
    case "mcq":
      return { mcq: 1, numerical: 0, msq: 0 };
    case "numerical":
      return { mcq: 0, numerical: 1, msq: 0 };
    case "msq":
      return { mcq: 0, numerical: 0, msq: 1 };
    case "custom":
      return config.typeMix;
    case "jee":
    default:
      return { mcq: 0.8, numerical: 0.2, msq: 0 };
  }
}

export function selectionRequestFor(config: BuilderConfig): SelectionRequest {
  const manualCount = manualCountTotal(config);
  const count =
    config.weightMode === "manual" && manualCount > 0
      ? manualCount
      : Math.max(1, config.count);
  const mode: Mode = config.mode === "rank_booster" ? "rank_booster" : config.mode;
  return {
    mode,
    scope: {
      subjectId: "phy",
      chapters: config.chapters,
      collections: config.mode === "rank_booster" ? ["phy:c11"] : config.collections,
      years: config.mode === "custom" ? config.years : [],
      types: [],
      includeRemoved: config.mode === "custom" && config.includeRemoved,
      excludeQuestionIds: [],
    },
    eligibility: "test",
    count,
    allocation: allocationFor(config),
    typeMix: typeMixFor(config),
    seed: config.seed,
  };
}

export function subjectSelectionRequestFor(
  config: BuilderConfig,
): import("./commands").MultiSelectionRequest {
  const subjects = config.subjects.length > 0 ? config.subjects : ["phy"];
  const subjectWeights = normalizeWeights(
    Object.fromEntries(
      subjects.map((subject) => [subject, config.subjectWeights[subject] ?? 1]),
    ),
  );
  return {
    mode: config.mode === "rank_booster" ? "rank_booster" : config.mode,
    subjects: subjects.map((subject) => {
      const subjectChapters = config.chapters.filter((chapter) =>
        chapter.startsWith(`${subject}:`),
      );
      return {
        subjectId: subject,
        chapters: subjectChapters,
        weight: subjectWeights[subject] ?? 1,
        allocation: allocationFor({ ...config, chapters: subjectChapters }),
        typeMix: typeMixFor(config),
      };
    }),
    count: Math.max(1, config.count),
    eligibility: "test",
    seed: config.seed,
  };
}

export function durationFor(config: BuilderConfig): number | null {
  if (config.autoDuration) return estimatedDurationSec(config.count);
  return config.durationSec > 0 ? config.durationSec : null;
}

export function formatDuration(seconds: number | null): string {
  if (!seconds) return "Untimed";
  const minutes = Math.round(seconds / 60);
  return `${minutes} min`;
}
