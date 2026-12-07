import { convertFileSrc, invoke, isTauri } from "@tauri-apps/api/core";

export interface Meta {
  questionCount: number;
}

export interface AppPaths {
  dataDir: string;
}

export type Mode =
  "mini" | "chapter" | "custom" | "rank_booster" | "revision" | "practice";

export type QuestionType = "mcq" | "numerical" | "msq";
export type Eligibility = "test" | "practice";

export interface Scope {
  subjectId: string | null;
  chapters: string[];
  collections: string[];
  years: number[];
  types: QuestionType[];
  includeRemoved: boolean;
  excludeQuestionIds: string[];
}

export interface ChapterWeight {
  chapterId: string;
  weight: number;
}

export interface ChapterCount {
  chapterId: string;
  count: number;
}

export type ChapterAllocation =
  "equal" | { weighted: ChapterWeight[] } | { manual: ChapterCount[] };

export interface TypeMix {
  mcq: number;
  numerical: number;
  msq: number;
}

export interface SubjectSelection {
  subjectId: string;
  chapters: string[];
  weight: number;
  allocation: ChapterAllocation;
  typeMix: TypeMix | null;
}

export interface MultiSelectionRequest {
  mode: Mode;
  subjects: SubjectSelection[];
  count: number;
  eligibility: Eligibility | null;
  seed: number;
}

export interface SubjectSelectionPlan {
  subjectId: string;
  requested: number;
  selectedCount: number;
  eligible: number;
  candidatePool: number;
  minCycle: number;
  chapters: ChapterDistribution[];
  types: TypeDistribution[];
  warnings: SelectionWarning[];
  questions: SelectedQuestion[];
}

export interface MultiSelectionPlan {
  mode: Mode;
  requested: number;
  selectedCount: number;
  subjects: SubjectSelectionPlan[];
  warnings: SelectionWarning[];
  questions: SelectedQuestion[];
}

export interface CreateMultiTestRequest {
  selection: MultiSelectionRequest;
  config: TestConfig;
}

export interface SelectionRequest {
  mode: Mode;
  scope: Scope;
  eligibility: Eligibility;
  count: number;
  allocation: ChapterAllocation;
  typeMix: TypeMix | null;
  seed: number;
}

export type SelectionWarning =
  | { kind: "noEligible"; requested: number }
  | { kind: "capped"; requested: number; available: number }
  | {
      kind: "chapterExhausted";
      chapterId: string;
      ideal: number;
      available: number;
    }
  | {
      kind: "typeShifted";
      qType: QuestionType;
      ideal: number;
      available: number;
    }
  | { kind: "underfilled"; requested: number; selected: number };

export interface SelectedQuestion {
  id: string;
  subjectId: string | null;
  chapterId: string | null;
  qType: QuestionType;
  duplicateClusterId: string | null;
  effectiveCycle: number;
}

export interface ChapterDistribution {
  chapterId: string;
  weight: number;
  available: number;
  selected: number;
}

export interface TypeDistribution {
  qType: QuestionType;
  available: number;
  selected: number;
}

export interface SelectionPlan {
  mode: Mode;
  requested: number;
  selectedCount: number;
  eligible: number;
  candidatePool: number;
  minCycle: number;
  chapters: ChapterDistribution[];
  types: TypeDistribution[];
  warnings: SelectionWarning[];
  questions: SelectedQuestion[];
}

export interface BrowseFilter {
  search: string | null;
  subjectId: string | null;
  chapters: string[];
  collections: string[];
  years: number[];
  types: QuestionType[];
  figures: boolean | null;
  includeDuplicates: boolean;
  includeRemoved: boolean;
  limit: number;
  offset: number;
}

export interface BrowseQuestion {
  id: string;
  stemMd: string;
  qType: QuestionType;
  chapterId: string | null;
  chapterName: string | null;
  sourceTitle: string | null;
  year: number | null;
  qno: number | null;
  sourceImage: string | null;
  figureCount: number;
  hasAnswer: boolean;
  isReported: boolean;
}

export interface BrowsePage {
  items: BrowseQuestion[];
  total: number;
  limit: number;
  offset: number;
}

export interface QuestionDetail {
  question: ExamQuestion;
  answer: AnswerView | null;
  solutionMd: string;
  solutionUrl: string | null;
  isReported: boolean;
}

export interface CollectionEntry {
  id: string;
  subjectId: string;
  title: string;
  kind: string;
  year: number | null;
  questionCount: number;
  testEligibleCount: number;
}

export interface SubjectOverview {
  id: string;
  code: string;
  name: string;
  isActive: boolean;
  questionCount: number;
  chapterCount: number;
  installed: boolean;
}

export interface ChapterEntry {
  id: string;
  subjectId: string;
  name: string;
  slug: string;
  classLevel: number | null;
  sortOrder: number;
  isRemoved: boolean;
  questionCount: number;
  testEligibleCount: number;
  practiceEligibleCount: number;
}

export interface MarkingScheme {
  mcqCorrect: number;
  mcqIncorrect: number;
  numericalCorrect: number;
  numericalIncorrect: number;
  msqCorrect: number;
  msqIncorrect: number;
}

export interface TestConfig {
  durationSec: number | null;
  marking: MarkingScheme;
}

export interface CreateTestRequest {
  selection: SelectionRequest;
  config: TestConfig;
}

export interface RevisionRequest {
  source: string;
  questionIds: string[];
  marking: MarkingScheme;
}

export interface ExamOption {
  label: string;
  textMd: string;
}

export interface ExamQuestion {
  id: string;
  position: number;
  section: string;
  qType: QuestionType;
  stemMd: string;
  options: ExamOption[];
  figures: string[];
  sourceImage: string | null;
  subjectId: string;
  subjectName: string;
  chapterId: string | null;
  chapterName: string | null;
  sourceTitle: string | null;
  year: number | null;
  qno: number | null;
  ocrStatus: string;
  response: unknown;
  marked: boolean;
  visited: boolean;
}

export interface ExamAttempt {
  id: string;
  mode: Mode;
  startedAt: string;
  durationSec: number | null;
  remainingSec: number | null;
  expired: boolean;
  begun: boolean;
  questions: ExamQuestion[];
}

export interface AttemptDeleteResult {
  attemptId: string;
  mode: Mode;
  questions: number;
  coverageRemoved: number;
  coverageDecremented: number;
  mistakesRemoved: number;
}

export interface SaveResponseResult {
  savedAt: string;
  answered: boolean;
}

export interface SubjectResult {
  subjectId: string;
  subjectName: string;
  total: number;
  correct: number;
  incorrect: number;
  unattempted: number;
  score: number;
  maxScore: number;
}

export interface ChapterResult {
  chapterId: string | null;
  chapterName: string | null;
  total: number;
  correct: number;
  incorrect: number;
  unattempted: number;
  score: number;
  maxScore: number;
}

export interface AttemptSummary {
  id: string;
  mode: Mode;
  status: string;
  startedAt: string;
  submittedAt: string | null;
  durationSec: number | null;
  usedSec: number;
  score: number;
  maxScore: number;
  total: number;
  correct: number;
  incorrect: number;
  unattempted: number;
  accuracy: number;
  subjects?: SubjectResult[];
  chapters: ChapterResult[];
}

export interface AnswerView {
  kind: string;
  letters: string[];
  exact: number | null;
  min: number | null;
  max: number | null;
  tolerance: number | null;
  text: string | null;
}

export interface ReviewQuestion {
  question: ExamQuestion;
  correct: boolean | null;
  marks: number;
  answer: AnswerView;
  solutionMd: string;
  solutionUrl: string | null;
  bookmarked: boolean;
}

export interface WeakChapter {
  chapterId: string | null;
  chapterName: string | null;
  subjectId: string;
  total: number;
  correct: number;
  incorrect: number;
  unattempted: number;
  accuracy: number;
  mistakes: number;
}

export interface AttemptReview {
  summary: AttemptSummary;
  questions: ReviewQuestion[];
}

export interface CoverageChapterProgress {
  chapterId: string;
  chapterName: string | null;
  total: number;
  seen: number;
  unseen: number;
  minCycle: number;
  maxCycle: number;
}

export interface CoverageProgress {
  mode: Mode;
  total: number;
  seen: number;
  unseen: number;
  percent: number;
  minCycle: number;
  maxCycle: number;
  chapters: CoverageChapterProgress[];
}

export interface PracticeConfig {
  scope: Scope;
  allocation: ChapterAllocation;
  seed: number;
}

export interface PracticeQuestion {
  sessionId: string;
  question: ExamQuestion;
}

export interface PracticeItemView {
  questionId: string;
  checked: boolean;
  correct: boolean | null;
  checkedAt: string | null;
}

export interface PracticeSessionView {
  id: string;
  startedAt: string;
  lastActiveAt: string | null;
  endedAt: string | null;
  items: PracticeItemView[];
}

export interface PracticeItemQuestion {
  question: ExamQuestion;
  checked: boolean;
  correct: boolean | null;
}

export interface PracticeCheckResult {
  sessionId: string;
  question: ExamQuestion;
  correct: boolean;
  marks: number;
  answer: AnswerView;
  solutionMd: string;
  solutionUrl: string | null;
  coverageRecorded: boolean;
  mistakeRecorded: boolean;
  firstCheck: boolean;
}

export interface MistakeEntry {
  questionId: string;
  wrongCount: number;
  lastWrongAt: string | null;
  stemMd: string;
  qType: QuestionType;
  chapterId: string | null;
  chapterName: string | null;
  sourceTitle: string | null;
  year: number | null;
  qno: number | null;
}

export interface BookmarkEntry {
  questionId: string;
  createdAt: string;
  stemMd: string;
  qType: QuestionType;
  chapterId: string | null;
  chapterName: string | null;
  sourceTitle: string | null;
  year: number | null;
  qno: number | null;
}

export interface ContentPackPreview {
  packId: string;
  version: string;
  questions: number;
  newQuestions: number;
  updatedQuestions: number;
  unchangedQuestions: number;
  retiredQuestions: number;
  duplicates: number;
  needsReview: number;
  testEligible: number;
  assets: number;
}

export interface ContentPackImportResult {
  packId: string;
  version: string;
  newQuestions: number;
  updatedQuestions: number;
  unchangedQuestions: number;
  retiredQuestions: number;
  assets: number;
}

export interface SettingsSnapshot {
  settings: Record<string, string>;
}

export interface ProgressExport {
  format: string;
  version: number;
  exportedAt: string;
  tables: Record<string, Array<Record<string, unknown>>>;
}

export interface ImportProgressResult {
  tables: Record<string, number>;
  replaced: boolean;
}

export class CommandError extends Error {
  constructor(
    message: string,
    readonly code: string | null = null,
    readonly cause?: unknown,
  ) {
    super(message);
    this.name = "CommandError";
  }
}

function userMessage(message: string): string {
  return message.replace(/phy:[a-z0-9:_-]+/gi, "this question");
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri()) {
    throw new CommandError(
      "Tauri IPC is unavailable. Run this screen through the desktop app.",
      "ipc_unavailable",
    );
  }

  try {
    return await invoke<T>(command, args);
  } catch (error) {
    if (
      typeof error === "object" &&
      error !== null &&
      "message" in error &&
      typeof (error as { message: unknown }).message === "string"
    ) {
      const payload = error as { message: string; code?: unknown };
      throw new CommandError(
        userMessage(payload.message),
        typeof payload.code === "string" ? payload.code : null,
        error,
      );
    }
    const message =
      typeof error === "string"
        ? error
        : error instanceof Error
          ? error.message
          : "Unknown IPC error";
    throw new CommandError(userMessage(message), null, error);
  }
}

export function getMeta(): Promise<Meta> {
  return call<Meta>("get_meta");
}

export function getAppPaths(): Promise<AppPaths> {
  return call<AppPaths>("get_app_paths");
}

export function assetUrl(path: string): string {
  return convertFileSrc(path);
}

export function listSubjects(): Promise<SubjectOverview[]> {
  return call<SubjectOverview[]>("list_subjects");
}

export function listRankChapters(): Promise<ChapterEntry[]> {
  return call<ChapterEntry[]>("list_rank_chapters");
}

export function listChapters(subjectId?: string): Promise<ChapterEntry[]> {
  return call<ChapterEntry[]>("list_chapters", { subjectId: subjectId ?? null });
}

export function browseQuestions(filter: BrowseFilter): Promise<BrowsePage> {
  return call<BrowsePage>("browse_questions", { filter });
}

export function getQuestionDetail(questionId: string): Promise<QuestionDetail> {
  return call<QuestionDetail>("get_question_detail", { questionId });
}

export function reportQuestion(questionId: string, reason: string): Promise<void> {
  return call<void>("report_question", { questionId, reason });
}

export function unreportQuestion(questionId: string): Promise<boolean> {
  return call<boolean>("unreport_question", { questionId });
}

export function listCollections(subjectId?: string): Promise<CollectionEntry[]> {
  return call<CollectionEntry[]>("list_collections", {
    subjectId: subjectId ?? null,
  });
}

export function previewMultiTest(
  request: MultiSelectionRequest,
): Promise<MultiSelectionPlan> {
  return call<MultiSelectionPlan>("preview_multi_test", { request });
}

export function createMultiTest(request: CreateMultiTestRequest): Promise<ExamAttempt> {
  return call<ExamAttempt>("create_multi_test", { request });
}

export function previewTest(request: SelectionRequest): Promise<SelectionPlan> {
  return call<SelectionPlan>("preview_test", { request });
}

export function getCoverageProgress(
  mode: Mode,
  scope: Scope,
  eligibility?: Eligibility,
): Promise<CoverageProgress> {
  return call<CoverageProgress>("get_coverage_progress", {
    mode,
    scope,
    eligibility: eligibility ?? null,
  });
}

export function createTest(request: CreateTestRequest): Promise<ExamAttempt> {
  return call<ExamAttempt>("create_test", { request });
}

export function createRevisionAttempt(request: RevisionRequest): Promise<ExamAttempt> {
  return call<ExamAttempt>("create_revision_attempt", { request });
}

export function beginAttempt(attemptId: string): Promise<boolean> {
  return call<boolean>("begin_attempt", { attemptId });
}

export function setQuestionMark(
  attemptId: string,
  questionId: string,
  marked: boolean,
): Promise<boolean> {
  return call<boolean>("set_question_mark", {
    attemptId,
    questionId,
    marked,
  });
}

export function markQuestionVisited(
  attemptId: string,
  questionId: string,
): Promise<boolean> {
  return call<boolean>("mark_question_visited", { attemptId, questionId });
}

export function getExamAttempt(attemptId: string): Promise<ExamAttempt> {
  return call<ExamAttempt>("get_exam_attempt", { attemptId });
}

export function saveResponse(
  attemptId: string,
  questionId: string,
  response: unknown,
): Promise<SaveResponseResult> {
  return call<SaveResponseResult>("save_response", {
    attemptId,
    questionId,
    response,
  });
}

export function submitAttempt(attemptId: string): Promise<AttemptSummary> {
  return call<AttemptSummary>("submit_attempt", { attemptId });
}

export function getAttemptResults(attemptId: string): Promise<AttemptSummary> {
  return call<AttemptSummary>("get_attempt_results", { attemptId });
}

export function reviewAttempt(attemptId: string): Promise<AttemptReview> {
  return call<AttemptReview>("review_attempt", { attemptId });
}

export function deleteAttempt(attemptId: string): Promise<AttemptDeleteResult> {
  return call<AttemptDeleteResult>("delete_attempt", { attemptId });
}

export function discardAttempt(attemptId: string): Promise<boolean> {
  return call<boolean>("discard_attempt", { attemptId });
}

export function listWeakChapters(
  subjectId?: string,
  limit = 8,
): Promise<WeakChapter[]> {
  return call<WeakChapter[]>("list_weak_chapters", {
    subjectId: subjectId ?? null,
    limit,
  });
}

export function listHistory(): Promise<AttemptSummary[]> {
  return call<AttemptSummary[]>("list_history");
}

export function startPractice(config: PracticeConfig): Promise<PracticeQuestion> {
  return call<PracticeQuestion>("start_practice", { config });
}

export function nextPracticeQuestion(
  sessionId: string,
): Promise<PracticeQuestion | null> {
  return call<PracticeQuestion | null>("next_practice_question", { sessionId });
}

export function getPracticeItem(
  sessionId: string,
  questionId: string,
): Promise<PracticeItemQuestion> {
  return call<PracticeItemQuestion>("get_practice_item", {
    sessionId,
    questionId,
  });
}

export function checkPracticeAnswer(
  sessionId: string,
  questionId: string,
  response: unknown,
): Promise<PracticeCheckResult> {
  return call<PracticeCheckResult>("check_practice_answer", {
    sessionId,
    questionId,
    response,
  });
}

export function getPracticeSession(sessionId: string): Promise<PracticeSessionView> {
  return call<PracticeSessionView>("get_practice_session", { sessionId });
}

export function endPracticeSession(sessionId: string): Promise<void> {
  return call<void>("end_practice_session", { sessionId });
}

export function listMistakes(subjectId?: string): Promise<MistakeEntry[]> {
  return call<MistakeEntry[]>("list_mistakes", {
    subjectId: subjectId ?? null,
  });
}

export function listBookmarks(subjectId?: string): Promise<BookmarkEntry[]> {
  return call<BookmarkEntry[]>("list_bookmarks", {
    subjectId: subjectId ?? null,
  });
}

export function setBookmark(questionId: string, bookmarked: boolean): Promise<boolean> {
  return call<boolean>("set_bookmark", { questionId, bookmarked });
}

export function listRevisionQuestions(source: string): Promise<string[]> {
  return call<string[]>("list_revision_questions", { source });
}

export function previewContentPack(path: string): Promise<ContentPackPreview> {
  return call<ContentPackPreview>("preview_content_pack", { path });
}

export function importContentPack(path: string): Promise<ContentPackImportResult> {
  return call<ContentPackImportResult>("import_content_pack", { path });
}

export function resetCoverage(mode: Mode, scope: Scope): Promise<number> {
  return call<number>("reset_coverage", { mode, scope });
}

export function getSettings(): Promise<SettingsSnapshot> {
  return call<SettingsSnapshot>("get_settings");
}

export function exportProgress(path: string): Promise<ProgressExport> {
  return call<ProgressExport>("export_progress", { path });
}

export function importProgress(
  path: string,
  replace: boolean,
): Promise<ImportProgressResult> {
  return call<ImportProgressResult>("import_progress", { path, replace });
}

export async function openExternalUrl(url: string): Promise<void> {
  if (!isTauri()) {
    window.open(url, "_blank", "noopener,noreferrer");
    return;
  }
  return call<void>("open_external_url", { url });
}

export function reportFrontendError(message: string, stack?: string): Promise<void> {
  return call<void>("report_frontend_error", { message, stack: stack ?? null });
}
