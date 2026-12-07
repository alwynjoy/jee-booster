import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { BrowseQuestion, ChapterEntry } from "../lib/commands";

vi.mock("../lib/commands", () => ({
  assetUrl: vi.fn((path: string) => `asset://localhost/${path}`),
  browseQuestions: vi.fn(),
  getQuestionDetail: vi.fn(),
  listChapters: vi.fn(),
  openExternalUrl: vi.fn().mockResolvedValue(undefined),
  reportQuestion: vi.fn(),
  unreportQuestion: vi.fn(),
}));

import {
  browseQuestions,
  getQuestionDetail,
  listChapters,
  openExternalUrl,
  reportQuestion,
  unreportQuestion,
} from "../lib/commands";
import { BrowsePage } from "./BrowsePage";

const chapter: ChapterEntry = {
  id: "phy:kinematics",
  subjectId: "phy",
  name: "Kinematics",
  slug: "kinematics",
  classLevel: null,
  sortOrder: 0,
  isRemoved: false,
  questionCount: 10,
  testEligibleCount: 10,
  practiceEligibleCount: 10,
};

const question: BrowseQuestion = {
  id: "phy:c7:001",
  stemMd: "A particle moves with $v^2 = u^2 + 2as$.",
  qType: "mcq",
  chapterId: "phy:kinematics",
  chapterName: "Kinematics",
  sourceTitle: "JEE Main 2020",
  year: 2020,
  qno: 1,
  sourceImage: null,
  figureCount: 0,
  hasAnswer: true,
  isReported: false,
};

describe("BrowsePage", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(listChapters).mockResolvedValue([chapter]);
    vi.mocked(browseQuestions).mockResolvedValue({
      items: [question],
      total: 1,
      limit: 20,
      offset: 0,
    });
    vi.mocked(reportQuestion).mockResolvedValue(undefined);
    vi.mocked(unreportQuestion).mockResolvedValue(true);
    vi.mocked(getQuestionDetail).mockResolvedValue({
      question: {
        id: "phy:c7:001",
        position: 1,
        section: "A",
        qType: "mcq",
        stemMd: "A particle moves with $v^2 = u^2 + 2as$.",
        options: [
          { label: "A", textMd: "$v = u + at$" },
          { label: "B", textMd: "$v^2 = u^2 + 2as$" },
          { label: "C", textMd: "$s = ut$" },
          { label: "D", textMd: "$a = 0$" },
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
      },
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
      isReported: false,
    });
  });

  it("searches with filters and reports a question", async () => {
    render(<BrowsePage />);

    expect(await screen.findByText(/a particle moves with/i)).toBeInTheDocument();

    const search = screen.getByPlaceholderText(/search question text/i);
    fireEvent.change(search, { target: { value: "kinematics" } });

    await waitFor(() => {
      const calls = vi.mocked(browseQuestions).mock.calls;
      expect(calls[calls.length - 1]?.[0].search).toBe("kinematics");
    });

    const report = screen.getByRole("button", { name: /report question/i });
    fireEvent.click(report);

    await waitFor(() => {
      expect(reportQuestion).toHaveBeenCalledWith(
        "phy:c7:001",
        "Reported from the question browser",
      );
    });
    expect(await screen.findByText("Reported")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /remove report/i })).toBeInTheDocument();
  });

  it("opens the full question with options, math and answer", async () => {
    render(<BrowsePage />);
    const card = await screen.findByRole("button", {
      name: /open question from kinematics/i,
    });
    fireEvent.click(card);

    const dialog = await screen.findByRole("dialog");
    expect(dialog).toHaveTextContent("Correct answer");
    expect(dialog).toHaveTextContent("Option B");
    expect(dialog).toHaveTextContent("Use the third equation of motion.");
    expect(dialog.querySelector(".katex")).not.toBeNull();
    expect(dialog).not.toHaveTextContent("phy:c7:001");
    expect(dialog).not.toHaveTextContent("$v^2 = u^2 + 2as$");

    fireEvent.click(
      within(dialog).getByRole("button", { name: /open video solution/i }),
    );
    expect(openExternalUrl).toHaveBeenCalledWith("https://youtu.be/example");
  });

  it("filters by chapter and type with accessible labels", async () => {
    render(<BrowsePage />);
    await screen.findByText(/a particle moves/i);

    fireEvent.change(screen.getByLabelText("Filter by chapter"), {
      target: { value: "phy:kinematics" },
    });
    fireEvent.change(screen.getByLabelText("Filter by question type"), {
      target: { value: "numerical" },
    });

    await waitFor(() => {
      const calls = vi.mocked(browseQuestions).mock.calls;
      expect(calls[calls.length - 1]?.[0].chapters).toEqual(["phy:kinematics"]);
    });
  });
});
