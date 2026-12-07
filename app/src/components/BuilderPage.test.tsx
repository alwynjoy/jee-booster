import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type {
  ChapterEntry,
  CollectionEntry,
  CoverageProgress,
  SelectionPlan,
} from "../lib/commands";

vi.mock("../lib/commands", () => ({
  createTest: vi.fn(),
  createMultiTest: vi.fn(),
  discardAttempt: vi.fn(),
  getCoverageProgress: vi.fn(),
  listChapters: vi.fn(),
  listCollections: vi.fn(),
  listSubjects: vi.fn(),
  listRankChapters: vi.fn().mockResolvedValue([]),
  previewTest: vi.fn(),
  previewMultiTest: vi.fn(),
}));

import {
  createTest,
  getCoverageProgress,
  listChapters,
  listCollections,
  listSubjects,
  previewTest,
} from "../lib/commands";
import { BuilderPage } from "./BuilderPage";

const chapters: ChapterEntry[] = [
  {
    id: "phy:kinematics",
    subjectId: "phy",
    name: "Kinematics",
    slug: "kinematics",
    classLevel: null,
    sortOrder: 0,
    isRemoved: false,
    questionCount: 20,
    testEligibleCount: 18,
    practiceEligibleCount: 20,
  },
  {
    id: "phy:modern-physics",
    subjectId: "phy",
    name: "Modern Physics",
    slug: "modern-physics",
    classLevel: null,
    sortOrder: 0,
    isRemoved: false,
    questionCount: 30,
    testEligibleCount: 28,
    practiceEligibleCount: 30,
  },
];

const collections: CollectionEntry[] = [
  {
    id: "phy:c1",
    subjectId: "phy",
    title: "JEE Main 2019",
    kind: "yearly",
    year: 2019,
    questionCount: 406,
    testEligibleCount: 400,
  },
];

const coverage: CoverageProgress = {
  mode: "mini",
  total: 48,
  seen: 12,
  unseen: 36,
  percent: 25,
  minCycle: 0,
  maxCycle: 1,
  chapters: [],
};

function plan(overrides: Partial<SelectionPlan> = {}): SelectionPlan {
  return {
    mode: "mini",
    requested: 10,
    selectedCount: 10,
    eligible: 46,
    candidatePool: 46,
    minCycle: 0,
    chapters: [
      {
        chapterId: "phy:kinematics",
        weight: 50,
        available: 18,
        selected: 5,
      },
      {
        chapterId: "phy:modern-physics",
        weight: 50,
        available: 28,
        selected: 5,
      },
    ],
    types: [
      { qType: "mcq", available: 40, selected: 8 },
      { qType: "numerical", available: 6, selected: 2 },
    ],
    warnings: [],
    questions: Array.from({ length: 10 }, (_, index) => ({
      id: `phy:q:${index}`,
      subjectId: "phy",
      chapterId: "phy:kinematics",
      qType: index < 8 ? ("mcq" as const) : ("numerical" as const),
      duplicateClusterId: null,
      effectiveCycle: 0,
    })),
    ...overrides,
  };
}

describe("BuilderPage", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.location.hash = "#/build/mini";
    vi.mocked(listChapters).mockResolvedValue(chapters);
    vi.mocked(listCollections).mockResolvedValue(collections);
    vi.mocked(listSubjects).mockResolvedValue([
      {
        id: "phy",
        code: "physics",
        name: "Physics",
        isActive: true,
        questionCount: 48,
        chapterCount: 2,
        installed: true,
      },
    ]);
    vi.mocked(previewTest).mockResolvedValue(plan());
    vi.mocked(getCoverageProgress).mockResolvedValue(coverage);
    vi.mocked(createTest).mockResolvedValue({
      id: "attempt-123",
      mode: "mini",
      startedAt: "2026-01-01 10:00:00",
      durationSec: 1500,
      remainingSec: 1500,
      expired: false,
      begun: true,
      questions: [],
    });
  });

  it("renders the approved mini-mock defaults and live preview", async () => {
    render(<BuilderPage mode="mini" />);

    expect(
      screen.getByRole("heading", { name: /a short full-syllabus test/i }),
    ).toBeInTheDocument();
    await waitFor(() => {
      expect(screen.getByLabelText("Question count")).toHaveValue(10);
    });
    expect(screen.getByLabelText("Duration in minutes")).toHaveValue(25);

    await waitFor(() => {
      expect(screen.getByText("Chapter distribution")).toBeInTheDocument();
    });
    expect(screen.getByText("Coverage in this scope")).toBeInTheDocument();
    expect(screen.getByText("25.0%")).toBeInTheDocument();
    expect(previewTest).toHaveBeenCalledWith(
      expect.objectContaining({
        mode: "mini",
        count: 10,
      }),
    );
  });

  it("shows cap and insufficiency warnings", async () => {
    vi.mocked(previewTest).mockResolvedValue(
      plan({
        selectedCount: 2,
        candidatePool: 2,
        warnings: [{ kind: "capped", requested: 10, available: 2 }],
      }),
    );

    render(<BuilderPage mode="mini" />);

    await waitFor(() => {
      expect(screen.getByRole("status")).toHaveTextContent(/capped/i);
    });
    expect(screen.getByRole("status")).toHaveTextContent("Only 2 unseen");
  });

  it("keeps Rank Booster on its own collection and 16 chapters", async () => {
    vi.mocked(previewTest).mockResolvedValue(
      plan({ mode: "rank_booster", selectedCount: 10 }),
    );

    render(<BuilderPage mode="rank_booster" />);

    await waitFor(() => {
      expect(previewTest).toHaveBeenCalledWith(
        expect.objectContaining({
          mode: "rank_booster",
          scope: expect.objectContaining({
            collections: ["phy:c11"],
            chapters: expect.arrayContaining([
              "phy:kinematics",
              "phy:modern-1",
              "phy:modern-2",
            ]),
          }),
        }),
      );
    });
    expect(screen.getByText(/16 of 16 chapters selected/i)).toBeInTheDocument();
  });

  it("creates a test from the live preview", async () => {
    render(<BuilderPage mode="mini" />);

    const buttons = await screen.findAllByRole("button", { name: /create test/i });
    expect(buttons).toHaveLength(2);
    await waitFor(() => buttons.forEach((button) => expect(button).toBeEnabled()));
    fireEvent.click(buttons[buttons.length - 1]);

    await waitFor(() => {
      expect(createTest).toHaveBeenCalledTimes(1);
    });
    expect(window.location.hash).toBe("#/test/attempt-123");
  });

  it("selects or clears all chapters in a class from the group checkbox", async () => {
    render(<BuilderPage mode="chapter" />);

    const class11 = await screen.findByRole("checkbox", {
      name: /select all class 11 chapters/i,
    });
    fireEvent.click(class11);

    await waitFor(() => {
      const calls = vi.mocked(previewTest).mock.calls;
      expect(calls[calls.length - 1]?.[0].scope.chapters).toEqual([
        "phy:modern-physics",
      ]);
    });

    fireEvent.click(class11);
    await waitFor(() => {
      const calls = vi.mocked(previewTest).mock.calls;
      expect(calls[calls.length - 1]?.[0].scope.chapters).toEqual([
        "phy:kinematics",
        "phy:modern-physics",
      ]);
    });
  });

  it("stays stable when every Class 12 Rank Booster chapter is cleared", async () => {
    render(<BuilderPage mode="rank_booster" />);
    const class12 = await screen.findByRole("checkbox", {
      name: /select all class 12 chapters/i,
    });
    fireEvent.click(class12);

    await waitFor(() => {
      const calls = vi.mocked(previewTest).mock.calls;
      expect(calls[calls.length - 1]?.[0].scope.chapters?.length).toBeLessThan(16);
    });
    expect(
      screen.getByRole("heading", { name: /the separate 260-question mode/i }),
    ).toBeInTheDocument();
  });

  it("supports manual allocation controls in Custom", async () => {
    render(<BuilderPage mode="custom" />);

    const manual = await screen.findByRole("button", { name: /manual counts/i });
    fireEvent.click(manual);

    expect(await screen.findByText(/questions allocated/i)).toHaveTextContent(
      "10 questions allocated",
    );
    expect(screen.getByLabelText("Kinematics question count")).toHaveValue(5);
  });
});
