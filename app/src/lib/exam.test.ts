import { describe, expect, it } from "vitest";
import type { ExamAttempt } from "./commands";
import {
  examCounts,
  examReducer,
  formatClock,
  initialExamState,
  isAnswered,
  paletteStatus,
} from "./exam";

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
      stemMd: "Q1",
      options: [
        { label: "A", textMd: "a" },
        { label: "B", textMd: "b" },
      ],
      figures: [],
      sourceImage: null,
      subjectId: "phy",
      subjectName: "Physics",
      chapterId: "phy:kinematics",
      chapterName: "Kinematics",
      sourceTitle: "Paper",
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
      stemMd: "Q2",
      options: [],
      figures: [],
      sourceImage: null,
      subjectId: "phy",
      subjectName: "Physics",
      chapterId: "phy:optics",
      chapterName: "Optics",
      sourceTitle: "Paper",
      year: 2020,
      qno: 2,
      ocrStatus: "ok",
      response: "4",
      marked: true,
      visited: true,
    },
  ],
};

describe("exam reducer", () => {
  it("loads saved responses, marks and visits", () => {
    const state = examReducer(initialExamState, { type: "load", attempt });
    expect(state.phase).toBe("active");
    expect(state.progress.q2).toEqual({
      response: "4",
      marked: true,
      visited: true,
    });
  });

  it("shows instructions until the attempt is begun", () => {
    const state = examReducer(initialExamState, {
      type: "load",
      attempt: { ...attempt, begun: false },
    });
    expect(state.phase).toBe("instructions");
    expect(examReducer(state, { type: "begin" }).phase).toBe("active");
  });

  it("edits, clears and marks responses", () => {
    let state = examReducer(initialExamState, { type: "load", attempt });
    state = examReducer(state, {
      type: "response",
      questionId: "q1",
      response: "B",
    });
    expect(paletteStatus(state.progress.q1)).toBe("answered");
    state = examReducer(state, {
      type: "mark",
      questionId: "q1",
      marked: true,
    });
    expect(paletteStatus(state.progress.q1)).toBe("answeredMarked");
    state = examReducer(state, { type: "clear", questionId: "q1" });
    expect(paletteStatus(state.progress.q1)).toBe("marked");
  });

  it("tracks navigation and palette counts", () => {
    let state = examReducer(initialExamState, { type: "load", attempt });
    state = examReducer(state, { type: "navigate", index: 1 });
    expect(state.current).toBe(1);
    expect(paletteStatus(state.progress.q1)).toBe("notVisited");
    expect(examCounts(state)).toEqual({
      answered: 1,
      unanswered: 1,
      marked: 1,
      notVisited: 1,
    });
  });

  it("counts down only while active", () => {
    let state = examReducer(initialExamState, { type: "load", attempt });
    state = examReducer(state, { type: "tick" });
    expect(state.remainingSec).toBe(599);
    state = examReducer(state, { type: "submitted", summary: {} as never });
    expect(examReducer(state, { type: "tick" }).remainingSec).toBe(599);
  });
});

describe("exam helpers", () => {
  it("detects answered values and formats time", () => {
    expect(isAnswered("A")).toBe(true);
    expect(isAnswered(["A", "B"])).toBe(true);
    expect(isAnswered([])).toBe(false);
    expect(isAnswered("  ")).toBe(false);
    expect(formatClock(59)).toBe("00:59");
    expect(formatClock(3661)).toBe("1:01:01");
  });
});
