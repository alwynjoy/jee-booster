import { render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: vi.fn(),
}));

vi.mock("./lib/commands", () => {
  class CommandError extends Error {
    constructor(message: string) {
      super(message);
      this.name = "CommandError";
    }
  }

  return {
    CommandError,
    getMeta: vi.fn(),
    getAppPaths: vi.fn(),
    getCoverageProgress: vi.fn(),
    listSubjects: vi.fn(),
    listRankChapters: vi.fn().mockResolvedValue([]),
    previewMultiTest: vi.fn(),
    createMultiTest: vi.fn(),
    listChapters: vi.fn(),
    listCollections: vi.fn(),
    previewTest: vi.fn(),
    createTest: vi.fn(),
    discardAttempt: vi.fn(),
    deleteAttempt: vi.fn(),
    beginAttempt: vi.fn(),
    saveResponse: vi.fn(),
    setQuestionMark: vi.fn(),
    markQuestionVisited: vi.fn(),
    submitAttempt: vi.fn(),
    getAttemptResults: vi.fn(),
    getExamAttempt: vi.fn(),
    startPractice: vi.fn(),
    getPracticeSession: vi.fn(),
    getPracticeItem: vi.fn(),
    nextPracticeQuestion: vi.fn(),
    checkPracticeAnswer: vi.fn(),
    endPracticeSession: vi.fn(),
    browseQuestions: vi.fn(),
    getQuestionDetail: vi.fn(),
    openExternalUrl: vi.fn().mockResolvedValue(undefined),
    reportQuestion: vi.fn(),
    unreportQuestion: vi.fn(),
    getSettings: vi.fn(),
    resetCoverage: vi.fn(),
    importCustomQuestions: vi.fn(),
    previewCustomImport: vi.fn(),
    reviewAttempt: vi.fn(),
    listHistory: vi.fn(),
    listMistakes: vi.fn(),
    listBookmarks: vi.fn(),
    setBookmark: vi.fn(),
    listWeakChapters: vi.fn(),
    createRevisionAttempt: vi.fn(),
    exportProgress: vi.fn(),
    importProgress: vi.fn(),
    reportFrontendError: vi.fn().mockResolvedValue(undefined),
    assetUrl: vi.fn((path: string) => `asset://localhost/${path.replace(/^\//, "")}`),
  };
});

import App from "./App";
import {
  CommandError,
  getAppPaths,
  getCoverageProgress,
  getMeta,
  listSubjects,
  getSettings,
  listChapters,
  listCollections,
  listHistory,
  listMistakes,
  listBookmarks,
  listWeakChapters,
  browseQuestions,
} from "./lib/commands";

const mockedGetMeta = vi.mocked(getMeta);
const mockedGetAppPaths = vi.mocked(getAppPaths);
const mockedGetCoverageProgress = vi.mocked(getCoverageProgress);
const mockedListSubjects = vi.mocked(listSubjects);

describe("App shell", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.location.hash = "#/";
    mockedGetMeta.mockResolvedValue({
      questionCount: 0,
    });
    mockedGetAppPaths.mockResolvedValue({
      dataDir: "/tmp/jee-booster",
    });
    vi.mocked(getSettings).mockResolvedValue({
      settings: {},
    });
    vi.mocked(listChapters).mockResolvedValue([]);
    vi.mocked(listCollections).mockResolvedValue([]);
    vi.mocked(browseQuestions).mockResolvedValue({
      items: [],
      total: 0,
      limit: 20,
      offset: 0,
    });
    vi.mocked(listHistory).mockResolvedValue([]);
    vi.mocked(listMistakes).mockResolvedValue([]);
    vi.mocked(listBookmarks).mockResolvedValue([]);
    vi.mocked(listWeakChapters).mockResolvedValue([]);
    mockedListSubjects.mockResolvedValue([
      {
        id: "phy",
        code: "physics",
        name: "Physics",
        isActive: true,
        questionCount: 2187,
        chapterCount: 33,
        installed: true,
      },
    ]);
    mockedGetCoverageProgress.mockResolvedValue({
      mode: "mini",
      total: 100,
      seen: 50,
      unseen: 50,
      percent: 50,
      minCycle: 0,
      maxCycle: 2,
      chapters: [],
    });
  });

  it("renders the home shell and local core status", async () => {
    render(<App />);

    expect(
      screen.getByRole("heading", { name: /practice with purpose/i }),
    ).toBeInTheDocument();
    expect(screen.getByRole("link", { name: "Create Test" })).toBeInTheDocument();
    expect(screen.getByRole("link", { name: "Practice" })).toBeInTheDocument();

    await waitFor(() => {
      expect(screen.getAllByText("Ready").length).toBeGreaterThan(0);
    });

    expect(screen.getByText("Physics")).toBeInTheDocument();
    expect(screen.getByText("2,187")).toBeInTheDocument();
    expect(screen.getByText("33")).toBeInTheDocument();
    expect(screen.getByText("Installed")).toBeInTheDocument();
    expect(screen.getByText("Mathematics")).toBeInTheDocument();
    expect(screen.getByText("Chemistry")).toBeInTheDocument();
    expect(screen.getAllByText("Not installed")).toHaveLength(2);
    expect(screen.queryByText(/schema/i)).not.toBeInTheDocument();
    expect(screen.queryByText(/asset protocol/i)).not.toBeInTheDocument();
  });

  it("picks up newly installed subject counts automatically", async () => {
    mockedListSubjects.mockResolvedValue([
      {
        id: "phy",
        code: "physics",
        name: "Physics",
        isActive: true,
        questionCount: 2187,
        chapterCount: 33,
        installed: true,
      },
      {
        id: "math",
        code: "mathematics",
        name: "Mathematics",
        isActive: true,
        questionCount: 120,
        chapterCount: 8,
        installed: true,
      },
    ]);

    render(<App />);

    expect(await screen.findByText("Mathematics")).toBeInTheDocument();
    expect(screen.getByText("120")).toBeInTheDocument();
    expect(screen.getByText("8")).toBeInTheDocument();
    expect(screen.getByText("Chemistry")).toBeInTheDocument();
    expect(screen.getAllByText("Installed")).toHaveLength(2);
  });

  it("renders the create-test placeholder route", () => {
    window.location.hash = "#/build";
    render(<App />);

    expect(screen.getByRole("heading", { name: /choose a mode/i })).toBeInTheDocument();
  });

  it("renders the settings route with data paths", async () => {
    window.location.hash = "#/settings";
    render(<App />);

    expect(
      screen.getByRole("heading", { name: /local data and coverage/i }),
    ).toBeInTheDocument();

    await waitFor(() => {
      expect(screen.getByText("/tmp/jee-booster")).toBeInTheDocument();
    });
  });

  it("shows a clear error when the core is unavailable", async () => {
    mockedGetMeta.mockRejectedValue(new CommandError("database unavailable"));

    render(<App />);

    await waitFor(() => {
      expect(screen.getByRole("alert")).toHaveTextContent("database unavailable");
    });
    expect(screen.getByText("Unavailable")).toBeInTheDocument();
  });
});
