"""P2 multi-source OCR bake-off.

Run:
    python -m tools.ocr.bakeoff
    python -m tools.ocr.bakeoff --no-terra
"""

from __future__ import annotations

import argparse
import json
from dataclasses import asdict, dataclass
from pathlib import Path

from tools.ocr.client import ExtractionResult, OcrClient
from tools.ocr.config import REPO_ROOT, load_settings
from tools.ocr.prompt import build_prompt
from tools.ocr.render import get_page_image
from tools.ocr.schema import completeness, to_dict
from tools.structure.index_parser import question_label_numbers

CHALLENGES = REPO_ROOT / "qbank" / "JEE 2027 Challenges"


@dataclass(frozen=True)
class Sample:
    source: str
    pdf_name: str
    page: int
    chapter_hint: str


SAMPLES: list[Sample] = [
    Sample(
        "C1",
        "Challenge 1_All PYQs of JEE Main 2019.pdf",
        5,
        "Kinematics",
    ),
    Sample(
        "C2",
        "Challenge 2_Top 200 Questions of JEE Main 2023 Physics.pdf",
        6,
        "Laws of Motion; Work Energy Power & Circular Motion",
    ),
    Sample(
        "C7",
        "Challenge 7_Top 100 Questions of JEE Main 2020 Physics.pdf",
        4,
        "Units Dimensions Errors & Vectors; Kinematics; Laws of Motion; Work Energy Power",
    ),
    Sample(
        "C9",
        "Challenge 9_Theoretical Ques 2020 to 2023 JEE Main.pdf",
        4,
        "Units Dimensions Errors & Vectors; Kinematics",
    ),
    Sample(
        "C14",
        "Challenge 14_30 Experiment & Instruments Questions_Eduniti.pdf",
        1,
        "Experiments & Instruments",
    ),
    Sample(
        "C15",
        "Challenge 15_Top 50 Circuit Questions_Full Physics.pdf",
        4,
        "Capacitors; Current Electricity; EMI; Semiconductors",
    ),
]


def _save_result(
    output_dir: Path,
    sample: Sample,
    result: ExtractionResult,
) -> Path:
    path = output_dir / f"{sample.source}_p{sample.page}_{result.model}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        json.dumps(
            {
                "source": sample.source,
                "pdf": sample.pdf_name,
                "page": sample.page,
                "model": result.model,
                "cacheHit": result.cache_hit,
                "usage": asdict(result.usage),
                "costStandardUsd": result.cost_standard_usd,
                "costBatchUsd": result.cost_batch_usd,
                "issues": [asdict(issue) for issue in result.issues],
                "extraction": to_dict(result.page),
            },
            ensure_ascii=False,
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )
    return path


def _page_row(
    sample: Sample,
    result: ExtractionResult,
    expected_labels: list[int],
) -> dict[str, object]:
    actual = [q.number for q in result.page.questions]
    return {
        "source": sample.source,
        "page": sample.page,
        "model": result.model,
        "cacheHit": result.cache_hit,
        "questions": len(actual),
        "expectedLabels": expected_labels,
        "missingLabels": sorted(set(expected_labels) - set(actual)),
        "extraLabels": sorted(set(actual) - set(expected_labels)),
        "completeness": completeness(result.page),
        "usage": asdict(result.usage),
        "costStandardUsd": round(result.cost_standard_usd, 6),
        "costBatchUsd": round(result.cost_batch_usd, 6),
        "issues": [asdict(issue) for issue in result.issues],
    }


def run_bakeoff(*, run_terra: bool = True, use_cache: bool = True) -> dict[str, object]:
    settings = load_settings()
    client = OcrClient(settings)
    output_dir = REPO_ROOT / "data" / "ocr_bakeoff"
    output_dir.mkdir(parents=True, exist_ok=True)

    rows: list[dict[str, object]] = []
    results: list[ExtractionResult] = []

    for sample in SAMPLES:
        pdf_path = CHALLENGES / sample.pdf_name
        image = get_page_image(pdf_path, sample.page, dpi=settings.dpi)
        prompt = build_prompt(
            source=sample.pdf_name,
            page_number=sample.page,
            chapter_hint=sample.chapter_hint,
        )
        result = client.extract_page(image, prompt, use_cache=use_cache)
        results.append(result)
        expected = question_label_numbers(pdf_path, sample.page)
        rows.append(_page_row(sample, result, expected))
        _save_result(output_dir, sample, result)
        print(
            f"{sample.source} p{sample.page}: {len(result.page.questions)} questions, "
            f"{result.usage.input_tokens + result.usage.output_tokens} tokens, "
            f"${result.cost_standard_usd:.4f}"
        )

    if run_terra:
        sample = SAMPLES[1]  # C2 p6, multi-column/split-question page
        pdf_path = CHALLENGES / sample.pdf_name
        image = get_page_image(pdf_path, sample.page, dpi=settings.dpi)
        prompt = build_prompt(
            source=sample.pdf_name,
            page_number=sample.page,
            chapter_hint=sample.chapter_hint,
        )
        result = client.extract_page(
            image,
            prompt,
            model=settings.escalation_model,
            use_cache=use_cache,
        )
        results.append(result)
        expected = question_label_numbers(pdf_path, sample.page)
        rows.append(_page_row(sample, result, expected))
        _save_result(output_dir, sample, result)
        print(
            f"escalation {sample.source} p{sample.page}: "
            f"{len(result.page.questions)} questions, "
            f"${result.cost_standard_usd:.4f}"
        )

    total_standard = sum(result.cost_standard_usd for result in results)
    total_batch = sum(result.cost_batch_usd for result in results)
    report = {
        "promptVersion": "p2-v1",
        "primaryModel": settings.model,
        "escalationModel": settings.escalation_model,
        "pages": len(results),
        "questions": sum(len(result.page.questions) for result in results),
        "validationIssues": sum(len(result.issues) for result in results),
        "totalCostStandardUsd": round(total_standard, 6),
        "totalCostBatchUsd": round(total_batch, 6),
        "underFiveDollarBudget": total_standard < 5.0,
        "rows": rows,
    }
    (output_dir / "report.json").write_text(
        json.dumps(report, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    return report


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--no-terra", action="store_true", help="skip Terra comparison")
    parser.add_argument("--no-cache", action="store_true", help="ignore cached responses")
    args = parser.parse_args()

    report = run_bakeoff(run_terra=not args.no_terra, use_cache=not args.no_cache)
    print(json.dumps(report, indent=2)[:4000])
    return 0 if report["underFiveDollarBudget"] else 2


if __name__ == "__main__":
    raise SystemExit(main())
