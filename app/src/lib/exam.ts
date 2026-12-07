import type { AttemptSummary, ExamAttempt, ExamQuestion } from "./commands";

export type ExamPhase =
  "loading" | "instructions" | "active" | "submitting" | "submitted" | "error";

export interface QuestionProgress {
  response: unknown;
  marked: boolean;
  visited: boolean;
}

export interface ExamState {
  phase: ExamPhase;
  attempt: ExamAttempt | null;
  current: number;
  progress: Record<string, QuestionProgress>;
  remainingSec: number;
  summary: AttemptSummary | null;
  error: string | null;
}

export const initialExamState: ExamState = {
  phase: "loading",
  attempt: null,
  current: 0,
  progress: {},
  remainingSec: 0,
  summary: null,
  error: null,
};

export type ExamAction =
  | { type: "load"; attempt: ExamAttempt }
  | { type: "begin" }
  | { type: "navigate"; index: number }
  | { type: "response"; questionId: string; response: unknown }
  | { type: "clear"; questionId: string }
  | { type: "mark"; questionId: string; marked: boolean }
  | { type: "visit"; questionId: string }
  | { type: "tick" }
  | { type: "submitting" }
  | { type: "submitted"; summary: AttemptSummary }
  | { type: "error"; message: string };

export function examReducer(state: ExamState, action: ExamAction): ExamState {
  switch (action.type) {
    case "load": {
      const progress: Record<string, QuestionProgress> = {};
      for (const question of action.attempt.questions) {
        progress[question.id] = {
          response: question.response ?? null,
          marked: question.marked,
          visited: question.visited,
        };
      }
      const remaining = action.attempt.remainingSec ?? 0;
      return {
        ...state,
        phase: action.attempt.begun
          ? remaining <= 0
            ? "submitting"
            : "active"
          : "instructions",
        attempt: action.attempt,
        current: 0,
        progress,
        remainingSec: remaining,
        error: null,
      };
    }
    case "begin":
      return { ...state, phase: "active" };
    case "navigate": {
      if (!state.attempt) return state;
      const index = Math.max(
        0,
        Math.min(action.index, state.attempt.questions.length - 1),
      );
      const question = state.attempt.questions[index];
      return {
        ...state,
        current: index,
        progress: question
          ? {
              ...state.progress,
              [question.id]: {
                ...state.progress[question.id],
                visited: true,
              },
            }
          : state.progress,
      };
    }
    case "response":
      return {
        ...state,
        progress: {
          ...state.progress,
          [action.questionId]: {
            response: action.response,
            marked: state.progress[action.questionId]?.marked ?? false,
            visited: true,
          },
        },
      };
    case "clear":
      return {
        ...state,
        progress: {
          ...state.progress,
          [action.questionId]: {
            response: null,
            marked: state.progress[action.questionId]?.marked ?? false,
            visited: true,
          },
        },
      };
    case "mark":
      return {
        ...state,
        progress: {
          ...state.progress,
          [action.questionId]: {
            response: state.progress[action.questionId]?.response ?? null,
            marked: action.marked,
            visited: true,
          },
        },
      };
    case "visit":
      return {
        ...state,
        progress: {
          ...state.progress,
          [action.questionId]: {
            response: state.progress[action.questionId]?.response ?? null,
            marked: state.progress[action.questionId]?.marked ?? false,
            visited: true,
          },
        },
      };
    case "tick":
      return state.phase === "active"
        ? { ...state, remainingSec: Math.max(0, state.remainingSec - 1) }
        : state;
    case "submitting":
      return { ...state, phase: "submitting" };
    case "submitted":
      return { ...state, phase: "submitted", summary: action.summary };
    case "error":
      return { ...state, phase: "error", error: action.message };
  }
}

export type PaletteStatus =
  "notVisited" | "unanswered" | "answered" | "marked" | "answeredMarked";

export function paletteStatus(progress: QuestionProgress | undefined): PaletteStatus {
  const answered = isAnswered(progress?.response);
  if (progress?.marked) return answered ? "answeredMarked" : "marked";
  if (!progress?.visited) return "notVisited";
  return answered ? "answered" : "unanswered";
}

export function isAnswered(response: unknown): boolean {
  if (response === null || response === undefined) return false;
  if (typeof response === "string") return response.trim().length > 0;
  if (Array.isArray(response)) return response.length > 0;
  return true;
}

export function examCounts(state: ExamState): {
  answered: number;
  unanswered: number;
  marked: number;
  notVisited: number;
} {
  let answered = 0;
  let marked = 0;
  let notVisited = 0;
  const questions = state.attempt?.questions ?? [];
  for (const question of questions) {
    const progress = state.progress[question.id];
    if (isAnswered(progress?.response)) answered += 1;
    if (progress?.marked) marked += 1;
    if (!progress?.visited) notVisited += 1;
  }
  return {
    answered,
    unanswered: questions.length - answered,
    marked,
    notVisited,
  };
}

export function currentQuestion(state: ExamState): ExamQuestion | null {
  return state.attempt?.questions[state.current] ?? null;
}

export function formatClock(seconds: number): string {
  const safe = Math.max(0, Math.floor(seconds));
  const hours = Math.floor(safe / 3600);
  const minutes = Math.floor((safe % 3600) / 60);
  const secs = safe % 60;
  return hours > 0
    ? `${hours}:${String(minutes).padStart(2, "0")}:${String(secs).padStart(2, "0")}`
    : `${String(minutes).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
}
