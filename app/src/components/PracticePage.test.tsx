import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ChapterEntry, ExamQuestion } from "../lib/commands";

vi.mock("../lib/commands", () => ({
  assetUrl: vi.fn((path: string) => `asset://localhost/${path}`),
  checkPracticeAnswer: vi.fn(),
  endPracticeSession: vi.fn(),
  getPracticeItem: vi.fn(),
  getPracticeSession: vi.fn(),
  listChapters: vi.fn(),
  nextPracticeQuestion: vi.fn(),
  startPractice: vi.fn(),
}));

import { getPracticeSession, listChapters, startPractice } from "../lib/commands";
import { PracticePage } from "./PracticePage";

const chapter: ChapterEntry = {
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
};

const question: ExamQuestion = {
  id: "q1",
  position: 1,
  section: "A",
  qType: "mcq",
  stemMd: "A question",
  options: [],
  figures: [],
  sourceImage: null,
  subjectId: "phy",
  subjectName: "Physics",
  chapterId: null,
  chapterName: null,
  sourceTitle: null,
  year: null,
  qno: null,
  ocrStatus: "ok",
  response: null,
  marked: false,
  visited: false,
};

describe("PracticePage", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
    window.location.hash = "#/practice";
    vi.mocked(listChapters).mockResolvedValue([chapter]);
    vi.mocked(getPracticeSession).mockRejectedValue(new Error("missing"));
    vi.mocked(startPractice).mockResolvedValue({
      sessionId: "session-1",
      question,
    });
  });

  it("starts a practice session with the selected chapters", async () => {
    render(<PracticePage />);

    expect(await screen.findByText(/1 of 1 chapters selected/i)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /start practice/i }));

    await waitFor(() => {
      expect(startPractice).toHaveBeenCalledWith(
        expect.objectContaining({
          scope: expect.objectContaining({
            chapters: ["phy:kinematics"],
          }),
        }),
      );
    });
    expect(window.location.hash).toBe("#/practice/session-1");
  });

  it("offers to resume a saved practice session", async () => {
    window.localStorage.setItem("jee-booster-practice-session", "session-9");
    vi.mocked(getPracticeSession).mockResolvedValue({
      id: "session-9",
      startedAt: "2026-01-01 10:00:00",
      lastActiveAt: null,
      endedAt: null,
      items: [],
    });

    render(<PracticePage />);

    expect(await screen.findByText("Continue where you left off")).toBeInTheDocument();
    expect(screen.getByRole("link", { name: /resume practice/i })).toHaveAttribute(
      "href",
      "#/practice/session-9",
    );
  });
});
