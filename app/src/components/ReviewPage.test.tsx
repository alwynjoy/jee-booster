import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { AttemptReview, ExamQuestion } from "../lib/commands";

vi.mock("../lib/commands", () => ({
  assetUrl: vi.fn((path: string) => `asset://localhost/${path}`),
  createRevisionAttempt: vi.fn(),
  openExternalUrl: vi.fn().mockResolvedValue(undefined),
  reviewAttempt: vi.fn(),
  setBookmark: vi.fn().mockResolvedValue(true),
}));

import {
  createRevisionAttempt,
  openExternalUrl,
  reviewAttempt,
  setBookmark,
} from "../lib/commands";
import { ReviewPage } from "./ReviewPage";

function question(
  id: string,
  stem: string,
  response: unknown,
  marked = false,
): ExamQuestion {
  return {
    id,
    position: 1,
    section: "A",
    qType: "mcq",
    stemMd: stem,
    options: [
      { label: "A", textMd: "First" },
      { label: "B", textMd: "Second" },
    ],
    figures: [],
    sourceImage: null,
    subjectId: "phy",
    subjectName: "Physics",
    chapterId: "phy:kinematics",
    chapterName: "Kinematics",
    sourceTitle: "JEE Main 2020",
    year: 2020,
    qno: 1,
    ocrStatus: "ok",
    response,
    marked,
    visited: true,
  };
}

const review: AttemptReview = {
  summary: {
    id: "attempt-1",
    mode: "mini",
    status: "submitted",
    startedAt: "2026-01-01 10:00:00",
    submittedAt: "2026-01-01 10:25:00",
    durationSec: 1500,
    usedSec: 1200,
    score: 4,
    maxScore: 12,
    total: 3,
    correct: 1,
    incorrect: 1,
    unattempted: 1,
    accuracy: 50,
    chapters: [],
  },
  questions: [
    {
      question: question("q1", "Correct question", "B"),
      correct: true,
      marks: 4,
      answer: {
        kind: "text",
        letters: ["B"],
        exact: null,
        min: null,
        max: null,
        tolerance: null,
        text: null,
      },
      solutionMd: "",
      solutionUrl: null,
      bookmarked: false,
    },
    {
      question: question("q2", "Incorrect marked question", "A", true),
      correct: false,
      marks: -1,
      answer: {
        kind: "text",
        letters: ["B"],
        exact: null,
        min: null,
        max: null,
        tolerance: null,
        text: null,
      },
      solutionMd: "This is the worked solution.",
      solutionUrl: "https://youtu.be/example",
      bookmarked: false,
    },
    {
      question: question("q3", "Unattempted question", null),
      correct: null,
      marks: 0,
      answer: {
        kind: "text",
        letters: ["A"],
        exact: null,
        min: null,
        max: null,
        tolerance: null,
        text: null,
      },
      solutionMd: "",
      solutionUrl: null,
      bookmarked: false,
    },
  ],
};

describe("ReviewPage", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(reviewAttempt).mockResolvedValue(review);
    vi.mocked(createRevisionAttempt).mockResolvedValue({
      id: "revision-1",
      mode: "revision",
      startedAt: "2026-01-01 11:00:00",
      durationSec: null,
      remainingSec: null,
      expired: false,
      begun: false,
      questions: [],
    });
  });

  it("filters questions and creates a revision from incorrect answers", async () => {
    render(<ReviewPage attemptId="attempt-1" />);

    expect(await screen.findByText("Correct question")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("tab", { name: /incorrect/i }));
    expect(screen.queryByText("Correct question")).not.toBeInTheDocument();
    expect(screen.getByText("Incorrect marked question")).toBeInTheDocument();
    expect(screen.getByText(/worked solution/i)).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: /reattempt incorrect/i }));
    await waitFor(() =>
      expect(createRevisionAttempt).toHaveBeenCalledWith(
        expect.objectContaining({
          source: "mistakes",
          questionIds: ["q2"],
        }),
      ),
    );
  });

  it("filters marked questions and toggles bookmarks", async () => {
    render(<ReviewPage attemptId="attempt-1" />);
    await screen.findByText("Correct question");

    fireEvent.click(screen.getByRole("tab", { name: /marked/i }));
    expect(screen.getByText("Incorrect marked question")).toBeInTheDocument();
    expect(screen.queryByText("Unattempted question")).not.toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: /^bookmark$/i }));
    await waitFor(() => expect(setBookmark).toHaveBeenCalledWith("q2", true));
    expect(await screen.findByText(/remove bookmark/i)).toBeInTheDocument();
  });

  it("opens the video solution through the external-link command", async () => {
    render(<ReviewPage attemptId="attempt-1" />);
    await screen.findByText("Incorrect marked question");
    fireEvent.click(screen.getByRole("button", { name: /open video solution/i }));
    await waitFor(() =>
      expect(openExternalUrl).toHaveBeenCalledWith("https://youtu.be/example"),
    );
  });
});
