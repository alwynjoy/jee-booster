import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ExamQuestion, PracticeCheckResult } from "../lib/commands";

vi.mock("../lib/commands", () => ({
  assetUrl: vi.fn((path: string) => `asset://localhost/${path}`),
  checkPracticeAnswer: vi.fn(),
  endPracticeSession: vi.fn(),
  getPracticeItem: vi.fn(),
  getPracticeSession: vi.fn(),
  nextPracticeQuestion: vi.fn(),
  openExternalUrl: vi.fn().mockResolvedValue(undefined),
}));

import {
  checkPracticeAnswer,
  endPracticeSession,
  getPracticeItem,
  getPracticeSession,
  nextPracticeQuestion,
  openExternalUrl,
} from "../lib/commands";
import { PracticeSessionPage } from "./PracticeSessionPage";

const question: ExamQuestion = {
  id: "phy:c7:001",
  position: 1,
  section: "A",
  qType: "mcq",
  stemMd: "A particle moves with constant acceleration.",
  options: [
    { label: "A", textMd: "First option" },
    { label: "B", textMd: "Second option" },
    { label: "C", textMd: "Third option" },
    { label: "D", textMd: "Fourth option" },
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
  response: null,
  marked: false,
  visited: false,
};

const result: PracticeCheckResult = {
  sessionId: "session-1",
  question: { ...question, response: "B" },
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
  solutionMd: "Use the third equation of motion.",
  solutionUrl: "https://youtu.be/example",
  coverageRecorded: true,
  mistakeRecorded: false,
  firstCheck: true,
};

describe("PracticeSessionPage", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.setItem("jee-booster-practice-session", "session-1");
    vi.mocked(getPracticeSession).mockResolvedValue({
      id: "session-1",
      startedAt: "2026-01-01 10:00:00",
      lastActiveAt: "2026-01-01 10:00:00",
      endedAt: null,
      items: [],
    });
    vi.mocked(nextPracticeQuestion).mockResolvedValue({
      sessionId: "session-1",
      question,
    });
    vi.mocked(checkPracticeAnswer).mockResolvedValue(result);
    vi.mocked(endPracticeSession).mockResolvedValue(undefined);
  });

  it("checks an answer, reveals the solution and completes the session", async () => {
    vi.mocked(nextPracticeQuestion)
      .mockResolvedValueOnce({ sessionId: "session-1", question })
      .mockResolvedValueOnce(null);

    render(<PracticeSessionPage sessionId="session-1" />);

    expect(
      await screen.findByText(/a particle moves with constant acceleration/i),
    ).toBeInTheDocument();
    expect(screen.queryByText("Correct answer")).not.toBeInTheDocument();

    fireEvent.click(screen.getByRole("radio", { name: /second option/i }));
    fireEvent.click(screen.getByRole("button", { name: /check answer/i }));

    await waitFor(() =>
      expect(checkPracticeAnswer).toHaveBeenCalledWith("session-1", "phy:c7:001", "B"),
    );
    expect(await screen.findByText("Correct")).toBeInTheDocument();
    expect(screen.getByText(/correct answer:/i)).toHaveTextContent("B");
    expect(screen.getByText(/third equation of motion/i)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /open video solution/i }));
    expect(openExternalUrl).toHaveBeenCalledWith("https://youtu.be/example");

    fireEvent.click(screen.getByRole("button", { name: /next question/i }));
    expect(await screen.findByText("Session complete")).toBeInTheDocument();
    expect(nextPracticeQuestion).toHaveBeenCalledTimes(2);
  });

  it("resumes a checked item without revealing answers for unchecked ones", async () => {
    vi.mocked(getPracticeSession).mockResolvedValue({
      id: "session-1",
      startedAt: "2026-01-01 10:00:00",
      lastActiveAt: "2026-01-01 10:00:00",
      endedAt: null,
      items: [
        {
          questionId: "phy:c7:001",
          checked: true,
          correct: true,
          checkedAt: "2026-01-01 10:01:00",
        },
      ],
    });
    vi.mocked(getPracticeItem).mockResolvedValue({
      question: { ...question, response: "B" },
      checked: true,
      correct: true,
    });

    render(<PracticeSessionPage sessionId="session-1" />);

    expect(await screen.findByText("Correct")).toBeInTheDocument();
    expect(checkPracticeAnswer).toHaveBeenCalledWith("session-1", "phy:c7:001", null);
    expect(screen.getByRole("button", { name: /next question/i })).toBeInTheDocument();
  });

  it("ends the session and clears the resume marker", async () => {
    vi.mocked(getPracticeSession).mockResolvedValue({
      id: "session-1",
      startedAt: "2026-01-01 10:00:00",
      lastActiveAt: null,
      endedAt: null,
      items: [],
    });

    render(<PracticeSessionPage sessionId="session-1" />);
    await screen.findByText(/a particle moves/i);
    fireEvent.click(screen.getByRole("button", { name: /end session/i }));

    await waitFor(() => expect(endPracticeSession).toHaveBeenCalledWith("session-1"));
    expect(window.localStorage.getItem("jee-booster-practice-session")).toBeNull();
  });
});
