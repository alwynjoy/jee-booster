import type { SubjectOverview } from "./commands";

const KNOWN_SUBJECTS = [
  { code: "physics", name: "Physics", aliases: ["physics", "phy"] },
  {
    code: "mathematics",
    name: "Mathematics",
    aliases: ["mathematics", "maths", "math"],
  },
  { code: "chemistry", name: "Chemistry", aliases: ["chemistry", "chem"] },
];

export function subjectCards(subjects: SubjectOverview[]): SubjectOverview[] {
  const remaining = [...subjects];
  const cards: SubjectOverview[] = KNOWN_SUBJECTS.map((known) => {
    const index = remaining.findIndex((subject) =>
      known.aliases.includes(subject.code.toLowerCase()),
    );
    if (index >= 0) return remaining.splice(index, 1)[0];
    return {
      id: known.code,
      code: known.code,
      name: known.name,
      isActive: false,
      questionCount: 0,
      chapterCount: 0,
      installed: false,
    };
  });
  return [...cards, ...remaining];
}

export function subjectName(subjectId: string, subjects: SubjectOverview[]): string {
  return (
    subjectCards(subjects).find((subject) => subject.id === subjectId)?.name ??
    subjectId
  );
}
