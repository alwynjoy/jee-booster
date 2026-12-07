import { render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { AttemptSummary } from "../lib/commands";

vi.mock("../lib/commands", () => ({
  getAttemptResults: vi.fn(),
  listWeakChapters: vi.fn(),
}));

import { getAttemptResults, listWeakChapters } from "../lib/commands";
import { ResultsPage } from "./ResultsPage";

const summary: AttemptSummary = {
  id: "attempt-1",
  mode: "mini",
  status: "submitted",
  startedAt: "2026-01-01 10:00:00",
  submittedAt: "2026-01-01 10:25:00",
  durationSec: 1500,
  usedSec: 1200,
  score: 12,
  maxScore: 20,
  total: 5,
  correct: 3,
  incorrect: 2,
  unattempted: 0,
  accuracy: 60,
  chapters: [
    {
      chapterId: "phy:kinematics",
      chapterName: "Kinematics",
      total: 3,
      correct: 2,
      incorrect: 1,
      unattempted: 0,
      score: 7,
      maxScore: 12,
    },
  ],
};

describe("ResultsPage", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(getAttemptResults).mockResolvedValue(summary);
    vi.mocked(listWeakChapters).mockResolvedValue([
      {
        chapterId: "phy:optics",
        chapterName: "Optics",
        subjectId: "phy",
        total: 2,
        correct: 0,
        incorrect: 2,
        unattempted: 0,
        accuracy: 0,
        mistakes: 2,
      },
    ]);
  });

  it("shows the scorecard and chapter breakdown", async () => {
    render(<ResultsPage attemptId="attempt-1" />);

    expect(
      await screen.findByText("12", { selector: ".result-score strong" }),
    ).toBeInTheDocument();
    expect(
      screen.getByText("out of 20", { selector: ".result-score span" }),
    ).toBeInTheDocument();
    expect(screen.getByText("Kinematics")).toBeInTheDocument();
    expect(screen.getByText("Optics")).toBeInTheDocument();
    expect(screen.getByRole("link", { name: /review answers/i })).toHaveAttribute(
      "href",
      "#/review/attempt-1",
    );
  });
});
