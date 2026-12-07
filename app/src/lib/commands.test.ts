import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  isTauri: vi.fn(() => true),
  convertFileSrc: vi.fn((path: string) => `asset://localhost/${path}`),
}));

import { invoke, isTauri } from "@tauri-apps/api/core";
import {
  CommandError,
  createTest,
  getExamAttempt,
  listChapters,
  saveResponse,
  submitAttempt,
} from "./commands";
import type { CreateTestRequest } from "./commands";

const mockedInvoke = vi.mocked(invoke);
const mockedIsTauri = vi.mocked(isTauri);

const request: CreateTestRequest = {
  selection: {
    mode: "mini",
    scope: {
      subjectId: "phy",
      chapters: [],
      collections: [],
      years: [],
      types: [],
      includeRemoved: false,
      excludeQuestionIds: [],
    },
    eligibility: "test",
    count: 5,
    allocation: "equal",
    typeMix: null,
    seed: 1,
  },
  config: {
    durationSec: 600,
    marking: {
      mcqCorrect: 4,
      mcqIncorrect: -1,
      numericalCorrect: 4,
      numericalIncorrect: 0,
      msqCorrect: 4,
      msqIncorrect: 0,
    },
  },
};

describe("typed command wrappers", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockedIsTauri.mockReturnValue(true);
  });

  it("passes structured requests through the create-test command", async () => {
    mockedInvoke.mockResolvedValue({ id: "attempt-1" });

    await createTest(request);

    expect(mockedInvoke).toHaveBeenCalledWith("create_test", { request });
  });

  it("uses camelCase argument names for simple commands", async () => {
    mockedInvoke.mockResolvedValue({ id: "attempt-1" });
    await getExamAttempt("attempt-1");
    expect(mockedInvoke).toHaveBeenCalledWith("get_exam_attempt", {
      attemptId: "attempt-1",
    });

    mockedInvoke.mockResolvedValue({ savedAt: "now", answered: true });
    await saveResponse("attempt-1", "phy:c7:001", "B");
    expect(mockedInvoke).toHaveBeenCalledWith("save_response", {
      attemptId: "attempt-1",
      questionId: "phy:c7:001",
      response: "B",
    });

    mockedInvoke.mockResolvedValue({ id: "attempt-1" });
    await submitAttempt("attempt-1");
    expect(mockedInvoke).toHaveBeenCalledWith("submit_attempt", {
      attemptId: "attempt-1",
    });
  });

  it("sends null for an omitted chapter subject", async () => {
    mockedInvoke.mockResolvedValue([]);
    await listChapters();
    expect(mockedInvoke).toHaveBeenCalledWith("list_chapters", {
      subjectId: null,
    });
  });

  it("surfaces typed command errors", async () => {
    mockedInvoke.mockRejectedValue({
      code: "invalid_data",
      message: "no eligible questions matched this scope",
    });

    await expect(createTest(request)).rejects.toMatchObject({
      name: "CommandError",
      code: "invalid_data",
      message: "no eligible questions matched this scope",
    });
  });

  it("hides internal question IDs from user-facing errors", async () => {
    mockedInvoke.mockRejectedValue({
      code: "invalid_data",
      message: "question not found: phy:c1:work-power-energy:001",
    });

    await expect(createTest(request)).rejects.toMatchObject({
      message: "question not found: this question",
    });
  });

  it("fails clearly outside the desktop shell", async () => {
    mockedIsTauri.mockReturnValue(false);

    await expect(listChapters()).rejects.toEqual(
      expect.objectContaining<Partial<CommandError>>({
        code: "ipc_unavailable",
      }),
    );
  });
});
