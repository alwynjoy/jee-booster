"""OCR prompt for page-level JEE question extraction."""

from __future__ import annotations

PROMPT_VERSION = "p2-v2-multisubject"

SYSTEM_PROMPT = """You are a precise document transcription engine for JEE
question papers. You transcribe printed questions into structured JSON. You never
solve questions, never add missing content, and never invent answers."""

USER_PROMPT_TEMPLATE = """Extract every question visible on this page.

Context:
- Subject: {subject}
- Source: {source}
- Page: {page_number}
{chapter_hint}
{subject_rules}

Return ONLY the JSON object matching the provided schema.

Rules:
1. Transcribe the stem exactly. Use LaTeX for all mathematics, symbols, units and
   equations. Inline math must use $...$; display math must use $$...$$.
2. Preserve the original wording, numbers, units and option order.
3. If options are printed as (1)-(4), map them to A-D. If they are printed as
   (a)-(d), map them to A-D.
4. MCQ/MSQ questions must have non-empty A-D option text. Numerical questions
   must have four empty option strings.
5. If a question is split across columns or wrapped to the top of the next
   column, combine all its parts into one question object.
6. A question number may be missing from the printed page; infer it from the
   sequence only when the surrounding numbering makes it unambiguous.
7. Ignore watermarks, logos, "EDUNITI", names, page headers/footers, QR codes
   and page numbers. Never include them in the question.
8. `figures` contains tight normalized bounding boxes for diagrams only;
   `regions` contains all question content boxes (stem, options, figure).
   Coordinates are 0..1 relative to the page, with (0,0) at top-left.
9. Set `type` to "mcq" for single-correct, "msq" for multiple-correct, and
   "numerical" for integer/numeric questions.
10. Use `notes` only for genuine ambiguity, not for solving or commentary.
11. Do not include an answer, solution or explanation.
"""


SUBJECT_RULES = {
    "physics": "",
    "mathematics": """
Subject-specific rules for Mathematics:
- Use LaTeX for matrices, determinants, vectors, limits, integrals, series and
  coordinate geometry.
- Preserve equation numbering and piecewise conditions exactly.
- Drawings of graphs or geometry remain figures, not text.
""",
    "chemistry": """
Subject-specific rules for Chemistry:
- Transcribe chemical formulae and reactions with mhchem inside math mode:
  $\\ce{2H2 + O2 -> 2H2O}$.
- Preserve subscripts, superscripts, charges, states (s/l/g/aq), arrows,
  equilibrium signs, temperatures, catalysts and reaction conditions.
- Represent complex organic structures as figures unless the printed structure
  is simple and can be transcribed unambiguously.
- Keep reagent labels, oxidation numbers and stereochemical marks exact.
""",
}


def build_prompt(
    *,
    subject: str = "Physics",
    source: str = "",
    page_number: int = 0,
    chapter_hint: str = "",
) -> str:
    hint = f"- Visible chapter heading(s): {chapter_hint}" if chapter_hint else ""
    rules = SUBJECT_RULES.get(subject.strip().lower(), "")
    return USER_PROMPT_TEMPLATE.format(
        subject=subject,
        source=source,
        page_number=page_number,
        chapter_hint=hint,
        subject_rules=rules.strip(),
    ).strip()
