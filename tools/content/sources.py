"""Source definitions for the full P3 extraction."""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
CHALLENGES = REPO_ROOT / "qbank" / "JEE 2027 Challenges"

C1_ANSWER_PAGES = {
    4,
    7,
    9,
    11,
    14,
    18,
    21,
    23,
    25,
    28,
    31,
    35,
    38,
    42,
    45,
    50,
    54,
    56,
    58,
    60,
    62,
    66,
    69,
    72,
}


@dataclass(frozen=True)
class Source:
    slug: str
    pdf_name: str
    title: str
    kind: str
    exam: str
    year: int | None
    index_page: int | None
    question_pages: tuple[int, ...]
    answer_pages: tuple[int, ...]
    numbering: str  # global | per_chapter
    default_chapter: str = ""
    key_markdown: str | None = None

    @property
    def pdf_path(self) -> Path:
        return CHALLENGES / self.pdf_name


SOURCES: tuple[Source, ...] = (
    Source(
        slug="c1",
        pdf_name="Challenge 1_All PYQs of JEE Main 2019.pdf",
        title="JEE Main 2019",
        kind="yearly",
        exam="JEE Main",
        year=2019,
        index_page=2,
        question_pages=tuple(p for p in range(3, 72) if p not in C1_ANSWER_PAGES),
        answer_pages=tuple(sorted(C1_ANSWER_PAGES)),
        numbering="per_chapter",
    ),
    Source(
        slug="c2",
        pdf_name="Challenge 2_Top 200 Questions of JEE Main 2023 Physics.pdf",
        title="JEE Main 2023 Top 200",
        kind="yearly",
        exam="JEE Main",
        year=2023,
        index_page=3,
        question_pages=tuple(range(4, 33)),
        answer_pages=(35, 36),
        numbering="global",
    ),
    Source(
        slug="c3",
        pdf_name="Challenge 3_Top 200 Questions of JEE Main 2024 Physics.pdf",
        title="JEE Main 2024 Top 200",
        kind="yearly",
        exam="JEE Main",
        year=2024,
        index_page=3,
        question_pages=tuple(range(4, 32)),
        answer_pages=(34, 35),
        numbering="global",
    ),
    Source(
        slug="c4",
        pdf_name="Challenge 4_Top 200 Questions of JEE Main 2022 Physics.pdf",
        title="JEE Main 2022 Top 200",
        kind="yearly",
        exam="JEE Main",
        year=2022,
        index_page=3,
        question_pages=tuple(range(4, 39)),
        answer_pages=(41, 42),
        numbering="global",
    ),
    Source(
        slug="c5",
        pdf_name="Challenge 5_Top 200 Questions of JEE Main 2025 Physics.pdf",
        title="JEE Main 2025 Top 200",
        kind="yearly",
        exam="JEE Main",
        year=2025,
        index_page=3,
        question_pages=tuple(range(4, 37)),
        answer_pages=(39, 40),
        numbering="global",
    ),
    Source(
        slug="c6",
        pdf_name="Challenge 6_Top 200 Questions of JEE Main 2021 Physics.pdf",
        title="JEE Main 2021 Top 200",
        kind="yearly",
        exam="JEE Main",
        year=2021,
        index_page=3,
        question_pages=tuple(range(4, 38)),
        answer_pages=(40, 41),
        numbering="global",
    ),
    Source(
        slug="c7",
        pdf_name="Challenge 7_Top 100 Questions of JEE Main 2020 Physics.pdf",
        title="JEE Main 2020 Top 100",
        kind="yearly",
        exam="JEE Main",
        year=2020,
        index_page=3,
        question_pages=tuple(range(4, 15)),
        answer_pages=(16,),
        numbering="global",
    ),
    Source(
        slug="c8",
        pdf_name="Challenge 8_Top 200 Questions of JEE Main 2026 Physics.pdf",
        title="JEE Main 2026 Top 200",
        kind="yearly",
        exam="JEE Main",
        year=2026,
        index_page=3,
        question_pages=tuple(range(4, 35)),
        answer_pages=(37, 38),
        numbering="global",
    ),
    Source(
        slug="c9",
        pdf_name="Challenge 9_Theoretical Ques 2020 to 2023 JEE Main.pdf",
        title="Theoretical Questions 2020–2023",
        kind="theoretical",
        exam="JEE Main",
        year=None,
        index_page=3,
        question_pages=tuple(range(4, 30)),
        answer_pages=(31,),
        numbering="global",
    ),
    Source(
        slug="c11",
        pdf_name="Challenge 11_Rank Booster Questions Physics.pdf",
        title="Rank Booster",
        kind="rank_booster",
        exam="JEE Main",
        year=None,
        index_page=3,
        question_pages=tuple(range(4, 44)),
        answer_pages=(),
        numbering="per_chapter",
        key_markdown="Challenge 11_Rank Booster Questions Physics_AnswerKey.md",
    ),
    Source(
        slug="c14",
        pdf_name="Challenge 14_30 Experiment & Instruments Questions_Eduniti.pdf",
        title="Experiments & Instruments",
        kind="experiments",
        exam="JEE Main",
        year=None,
        index_page=None,
        question_pages=tuple(range(1, 6)),
        answer_pages=(6,),
        numbering="global",
        default_chapter="Experiments & Instruments",
    ),
    Source(
        slug="c15",
        pdf_name="Challenge 15_Top 50 Circuit Questions_Full Physics.pdf",
        title="Circuit Questions 2020–2026",
        kind="circuits",
        exam="JEE Main",
        year=None,
        index_page=None,
        question_pages=tuple(range(4, 12)),
        answer_pages=(13,),
        numbering="global",
        default_chapter="Circuits",
    ),
)


SOURCE_BY_SLUG = {source.slug: source for source in SOURCES}
