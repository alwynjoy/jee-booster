import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { AttemptSummary, ExamAttempt } from "../lib/commands";

vi.mock("../lib/commands", () => ({
  assetUrl: vi.fn((path: string) => `asset://localhost/${path}`),
  beginAttempt: vi.fn(),
  discardAttempt: vi.fn(),
  getAttemptResults: vi.fn(),
  getExamAttempt: vi.fn(),
  markQuestionVisited: vi.fn().mockResolvedValue(true),
  saveResponse: vi.fn().mockResolvedValue({ savedAt: "now", answered: true }),
  setQuestionMark: vi.fn().mockResolvedValue(true),
  submitAttempt: vi.fn(),
}));

import {
  beginAttempt,
  discardAttempt,
  getExamAttempt,
  markQuestionVisited,
  saveResponse,
  setQuestionMark,
  submitAttempt,
} from "../lib/commands";
import { ExamPage } from "./ExamPage";

const attempt: ExamAttempt = {
  id: "attempt-1",
  mode: "mini",
  startedAt: "2026-01-01 10:00:00",
  durationSec: 600,
  remainingSec: 600,
  expired: false,
  begun: true,
  questions: [
    {
      id: "q1",
      position: 1,
      section: "A",
      qType: "mcq",
      stemMd: "A particle moves with $v=u+at$.",
      options: ["A", "B", "C", "D"].map((label) => ({
        label,
        textMd: `Option ${label}`,
      })),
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
    },
    {
      id: "q2",
      position: 2,
      section: "B",
      qType: "numerical",
      stemMd: "Find the value.",
      options: [],
      figures: [],
      sourceImage: null,
      subjectId: "phy",
      subjectName: "Physics",
      chapterId: "phy:optics",
      chapterName: "Optics",
      sourceTitle: "JEE Main 2020",
      year: 2020,
      qno: 2,
      ocrStatus: "ok",
      response: null,
      marked: false,
      visited: false,
    },
  ],
};

const summary: AttemptSummary = {
  id: "attempt-1",
  mode: "mini",
  status: "submitted",
  startedAt: "2026-01-01 10:00:00",
  submittedAt: "2026-01-01 10:05:00",
  durationSec: 600,
  usedSec: 300,
  score: 4,
  maxScore: 8,
  total: 2,
  correct: 1,
  incorrect: 1,
  unattempted: 0,
  accuracy: 50,
  chapters: [],
};

describe("ExamPage", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(getExamAttempt).mockResolvedValue(attempt);
    vi.mocked(beginAttempt).mockResolvedValue(true);
    vi.mocked(discardAttempt).mockResolvedValue(true);
    vi.mocked(submitAttempt).mockResolvedValue(summary);
    window.location.hash = "#/test/attempt-1";
  });

  it("shows instructions and begins the timed attempt", async () => {
    vi.mocked(getExamAttempt)
      .mockResolvedValueOnce({ ...attempt, begun: false })
      .mockResolvedValueOnce(attempt);

    render(<ExamPage attemptId="attempt-1" />);

    expect(
      await screen.findByRole("heading", { name: /mini mock/i }),
    ).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /begin test/i }));

    await waitFor(() => expect(beginAttempt).toHaveBeenCalledWith("attempt-1"));
    expect(await screen.findByText("Question palette")).toBeInTheDocument();
  });

  it("answers, marks, navigates and submits the paper", async () => {
    render(<ExamPage attemptId="attempt-1" />);

    expect(await screen.findByText("Question palette")).toBeInTheDocument();
    expect(screen.queryByText("Correct answer")).not.toBeInTheDocument();

    fireEvent.click(screen.getByRole("radio", { name: /option b/i }));
    await waitFor(() =>
      expect(saveResponse).toHaveBeenCalledWith("attempt-1", "q1", "B"),
    );

    fireEvent.click(screen.getByRole("button", { name: /mark for review/i }));
    await waitFor(() =>
      expect(setQuestionMark).toHaveBeenCalledWith("attempt-1", "q1", true),
    );

    fireEvent.click(screen.getByRole("button", { name: /save & next/i }));
    expect(await screen.findByText("Find the value.")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: /^4$/ }));
    fireEvent.click(screen.getByRole("button", { name: /^5$/ }));
    await waitFor(() =>
      expect(saveResponse).toHaveBeenCalledWith("attempt-1", "q2", "45"),
    );

    fireEvent.click(screen.getByRole("button", { name: /^submit$/i }));
    expect(await screen.findByRole("dialog")).toHaveTextContent("Answered");
    fireEvent.click(screen.getByRole("button", { name: /submit paper/i }));

    await waitFor(() => expect(submitAttempt).toHaveBeenCalledWith("attempt-1"));
    expect(await screen.findByText("Paper complete")).toBeInTheDocument();
    expect(screen.getByText("50.0%")).toBeInTheDocument();
  });

  it("restores saved responses after a reload", async () => {
    vi.mocked(getExamAttempt).mockResolvedValue({
      ...attempt,
      questions: [
        {
          ...attempt.questions[0],
          response: "A",
          marked: true,
          visited: true,
        },
        attempt.questions[1],
      ],
    });

    render(<ExamPage attemptId="attempt-1" />);

    const option = await screen.findByRole("radio", { name: /option a/i });
    expect(option).toHaveAttribute("aria-checked", "true");
    expect(markQuestionVisited).toHaveBeenCalledWith("attempt-1", "q1");
  });

  it("exits without submitting and releases the questions", async () => {
    render(<ExamPage attemptId="attempt-1" />);
    await screen.findByText("Question palette");

    fireEvent.click(screen.getByRole("button", { name: /exit test/i }));
    const dialog = await screen.findByRole("dialog", {
      name: /exit without submitting/i,
    });
    expect(dialog).toHaveTextContent(/will not be scored/i);
    expect(discardAttempt).not.toHaveBeenCalled();

    fireEvent.click(within(dialog).getByRole("button", { name: /exit test/i }));

    await waitFor(() => expect(discardAttempt).toHaveBeenCalledWith("attempt-1"));
    expect(window.location.hash).toBe("#/");
    expect(submitAttempt).not.toHaveBeenCalled();
  });

  it("auto-submits an expired attempt", async () => {
    vi.mocked(getExamAttempt).mockResolvedValue({
      ...attempt,
      expired: true,
      remainingSec: 0,
    });

    render(<ExamPage attemptId="attempt-1" />);

    await waitFor(() => expect(submitAttempt).toHaveBeenCalledWith("attempt-1"));
  });
});
