import { describe, expect, it } from "vitest";
import type { ChapterEntry } from "./commands";
import {
  RANK_BOOSTER_CHAPTERS,
  allocationFor,
  defaultConfig,
  distributeManualEvenly,
  durationFor,
  estimatedDurationSec,
  groupChapters,
  manualCountTotal,
  normalizeWeights,
  selectionRequestFor,
  typeMixFor,
  weightsForChapters,
} from "./builders";

function chapter(id: string, name: string): ChapterEntry {
  return {
    id,
    subjectId: "phy",
    name,
    slug: id.replace("phy:", ""),
    classLevel: null,
    sortOrder: 0,
    isRemoved: false,
    questionCount: 10,
    testEligibleCount: 10,
    practiceEligibleCount: 10,
  };
}

const chapters = [
  chapter("phy:kinematics", "Kinematics"),
  chapter("phy:modern-physics", "Modern Physics"),
  chapter("phy:optics", "Optics"),
];

describe("builder defaults", () => {
  it("matches the approved mini-mock defaults", () => {
    const config = defaultConfig("mini", chapters);
    expect(config.count).toBe(10);
    expect(config.durationSec).toBe(1500);
    expect(config.autoDuration).toBe(true);
    expect(config.chapters).toEqual(chapters.map((chapter) => chapter.id));
    expect(config.weightMode).toBe("jee");
    expect(config.typeMode).toBe("jee");
  });

  it("scopes rank booster to its own 16-chapter collection", () => {
    const config = defaultConfig("rank_booster", chapters);
    expect(config.collections).toEqual(["phy:c11"]);
    expect(config.chapters).toHaveLength(16);
    expect(config.chapters).toEqual(RANK_BOOSTER_CHAPTERS.map((chapter) => chapter.id));
    expect(selectionRequestFor(config).scope.collections).toEqual(["phy:c11"]);
    expect(selectionRequestFor(config).mode).toBe("rank_booster");
  });
});

describe("weight controls", () => {
  it("normalises weights to exactly 100", () => {
    const normalized = normalizeWeights({ a: 1, b: 1, c: 1 });
    expect(Object.values(normalized).reduce((sum, value) => sum + value, 0)).toBe(100);
    expect(normalized.a).toBe(34);
    expect(normalized.b).toBe(33);
    expect(normalized.c).toBe(33);
  });

  it("falls back to equal shares when every weight is zero", () => {
    const normalized = normalizeWeights({ a: 0, b: 0 });
    expect(normalized).toEqual({ a: 50, b: 50 });
  });

  it("redistributes JEE weights within a selected chapter subset", () => {
    const normalized = weightsForChapters(["phy:modern-physics", "phy:ray-optics"]);
    expect(normalized["phy:modern-physics"]).toBe(57);
    expect(normalized["phy:ray-optics"]).toBe(43);
    expect(Object.values(normalized).reduce((sum, value) => sum + value, 0)).toBe(100);
  });
});

describe("manual allocation", () => {
  it("distributes counts evenly and preserves the total", () => {
    const counts = distributeManualEvenly(["a", "b", "c"], 10);
    expect(counts).toEqual({ a: 4, b: 3, c: 3 });
  });

  it("builds a manual selection request from the steppers", () => {
    const config = defaultConfig("custom", chapters);
    config.weightMode = "manual";
    config.manualCounts = { "phy:kinematics": 5, "phy:optics": 3 };
    const request = selectionRequestFor(config);
    expect(request.count).toBe(8);
    expect(request.allocation).toEqual({
      manual: [
        { chapterId: "phy:kinematics", count: 5 },
        { chapterId: "phy:modern-physics", count: 0 },
        { chapterId: "phy:optics", count: 3 },
      ],
    });
    expect(manualCountTotal(config)).toBe(8);
    expect(allocationFor(config)).toEqual(request.allocation);
  });
});

describe("type and timing controls", () => {
  it("maps the type presets", () => {
    const config = defaultConfig("mini", chapters);
    expect(typeMixFor(config)).toEqual({ mcq: 0.8, numerical: 0.2, msq: 0 });
    config.typeMode = "mcq";
    expect(typeMixFor(config)).toEqual({ mcq: 1, numerical: 0, msq: 0 });
    config.typeMode = "custom";
    config.typeMix = { mcq: 0.6, numerical: 0.3, msq: 0.1 };
    expect(typeMixFor(config)).toEqual(config.typeMix);
  });

  it("auto-calculates 2.5 minutes per question", () => {
    const config = defaultConfig("mini", chapters);
    config.count = 20;
    expect(estimatedDurationSec(20)).toBe(3000);
    expect(durationFor(config)).toBe(3000);
    config.autoDuration = false;
    config.durationSec = 2400;
    expect(durationFor(config)).toBe(2400);
  });
});

describe("chapter grouping", () => {
  it("groups class 11 and class 12 chapters", () => {
    const groups = groupChapters([
      chapter("phy:kinematics", "Kinematics"),
      chapter("phy:modern-physics", "Modern Physics"),
    ]);
    expect(groups.map((group) => group.label)).toEqual(["Class 11", "Class 12"]);
  });
});
