import type { MarkingScheme } from "./commands";

export const JEE_MARKING: MarkingScheme = {
  mcqCorrect: 4,
  mcqIncorrect: -1,
  numericalCorrect: 4,
  numericalIncorrect: 0,
  msqCorrect: 4,
  msqIncorrect: 0,
};

export const PRACTICE_MARKING: MarkingScheme = {
  ...JEE_MARKING,
  mcqIncorrect: 0,
};
