import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { AttemptSummary, BookmarkEntry, MistakeEntry } from "../lib/commands";

vi.mock("../lib/commands", () => ({
  createRevisionAttempt: vi.fn(),
  deleteAttempt: vi.fn(),
  exportProgress: vi.fn(),
  importProgress: vi.fn(),
  listBookmarks: vi.fn(),
  listHistory: vi.fn(),
  listMistakes: vi.fn(),
  listWeakChapters: vi.fn(),
  setBookmark: vi.fn().mockResolvedValue(false),
}));

import {
  createRevisionAttempt,
  deleteAttempt,
  listBookmarks,
  listHistory,
  listMistakes,
  listWeakChapters,
  setBookmark,
} from "../lib/commands";
import { HistoryPage } from "./HistoryPage";

const submitted: AttemptSummary = {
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
  chapters: [],
};

const active: AttemptSummary = {
  ...submitted,
  id: "attempt-2",
  status: "active",
  submittedAt: null,
  score: 0,
};

const mistake: MistakeEntry = {
  questionId: "phy:q:1",
  wrongCount: 2,
  lastWrongAt: "2026-01-01 10:00:00",
  stemMd: "A mistaken question",
  qType: "mcq",
  chapterId: "phy:kinematics",
  chapterName: "Kinematics",
  sourceTitle: "JEE Main 2020",
  year: 2020,
  qno: 1,
};

const bookmark: BookmarkEntry = {
  questionId: "phy:q:2",
  createdAt: "2026-01-01 10:00:00",
  stemMd: "A bookmarked question",
  qType: "mcq",
  chapterId: "phy:optics",
  chapterName: "Optics",
  sourceTitle: "JEE Main 2020",
  year: 2020,
  qno: 2,
};

const paths = {
  dataDir: "/tmp/jee-booster",
};

describe("HistoryPage", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(listHistory).mockResolvedValue([submitted, active]);
    vi.mocked(listMistakes).mockResolvedValue([mistake]);
    vi.mocked(listBookmarks).mockResolvedValue([bookmark]);
    vi.mocked(listWeakChapters).mockResolvedValue([]);
    vi.mocked(createRevisionAttempt).mockResolvedValue({
      id: "revision-1",
      mode: "revision",
      startedAt: "2026-01-01 12:00:00",
      durationSec: null,
      remainingSec: null,
      expired: false,
      begun: false,
      questions: [],
    });
  });

  it("lists attempts with resume, result and review actions", async () => {
    render(<HistoryPage tab="attempts" paths={paths} />);

    expect(await screen.findByRole("link", { name: "Resume" })).toHaveAttribute(
      "href",
      "#/test/attempt-2",
    );
    expect(screen.getByRole("link", { name: "Result" })).toHaveAttribute(
      "href",
      "#/results/attempt-1",
    );
    expect(screen.getByRole("link", { name: "Review" })).toHaveAttribute(
      "href",
      "#/review/attempt-1",
    );
    expect(
      screen.getByDisplayValue("/tmp/jee-booster/progress.json"),
    ).toBeInTheDocument();
  });

  it("creates a revision from selected mistakes", async () => {
    render(<HistoryPage tab="mistakes" paths={paths} />);

    expect(await screen.findByText("A mistaken question")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /select all/i }));
    fireEvent.click(screen.getByRole("button", { name: /revise selected/i }));

    await waitFor(() =>
      expect(createRevisionAttempt).toHaveBeenCalledWith(
        expect.objectContaining({
          source: "mistakes",
          questionIds: ["phy:q:1"],
        }),
      ),
    );
  });

  it("deletes an attempt after in-app confirmation", async () => {
    vi.mocked(deleteAttempt).mockResolvedValue({
      attemptId: "attempt-1",
      mode: "mini",
      questions: 5,
      coverageRemoved: 5,
      coverageDecremented: 0,
      mistakesRemoved: 2,
    });

    render(<HistoryPage tab="attempts" paths={paths} />);
    await screen.findByRole("link", { name: "Result" });

    fireEvent.click(screen.getAllByRole("button", { name: "Delete" })[0]);
    const dialog = await screen.findByRole("dialog", {
      name: /delete this attempt/i,
    });
    expect(deleteAttempt).not.toHaveBeenCalled();
    fireEvent.click(within(dialog).getByRole("button", { name: /delete attempt/i }));

    await waitFor(() => expect(deleteAttempt).toHaveBeenCalledWith("attempt-1"));
    expect(await screen.findByText(/attempt deleted/i)).toBeInTheDocument();
  });

  it("removes a bookmark from the bookmark list", async () => {
    render(<HistoryPage tab="bookmarks" paths={paths} />);

    expect(await screen.findByText("A bookmarked question")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Remove" }));

    await waitFor(() => expect(setBookmark).toHaveBeenCalledWith("phy:q:2", false));
  });
});
