"""P3 full extraction: OCR every question page with caching and retries."""

from __future__ import annotations

import argparse
import json
import threading
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from dataclasses import asdict, dataclass
from pathlib import Path

from tools.content.sources import REPO_ROOT, SOURCES, Source
from tools.ocr.client import ExtractionResult, OcrClient, OcrError
from tools.ocr.config import load_settings
from tools.ocr.prompt import build_prompt
from tools.ocr.render import get_page_image
from tools.ocr.schema import to_dict
from tools.structure.index_parser import parse_index_page


@dataclass
class PageOutcome:
    source: str
    page: int
    model: str
    questions: int
    issues: int
    cost_usd: float
    cache_hit: bool
    error: str = ""


def chapter_hints(source: Source) -> dict[int, str]:
    """Map pages to the chapter that starts at or before them."""
    if not source.index_page:
        return {}
    try:
        rows = parse_index_page(source.pdf_path, source.index_page)
    except Exception:
        return {}
    starts = sorted((row.page, row.name) for row in rows)
    hints: dict[int, str] = {}
    for page in source.question_pages:
        current = ""
        same_page: list[str] = []
        for start, name in starts:
            if start < page:
                current = name
            elif start == page:
                if current:
                    same_page.append(current)
                same_page.append(name)
                current = name
            else:
                break
        names = []
        for name in [current, *same_page]:
            if name and name not in names:
                names.append(name)
        if names:
            hints[page] = "; ".join(reversed(names))
    return hints


def _retry(
    client: OcrClient,
    image,
    prompt: str,
    *,
    model: str,
    attempts: int = 3,
    use_cache: bool = True,
) -> ExtractionResult:
    last_error: Exception | None = None
    for attempt in range(attempts):
        try:
            return client.extract_page(
                image, prompt, model=model, use_cache=use_cache
            )
        except Exception as error:  # noqa: BLE001 - provider/runtime errors vary
            last_error = error
            time.sleep(1.5 * (attempt + 1))
    raise last_error or OcrError("OCR failed")


def extract_source(
    source: Source,
    client: OcrClient,
    *,
    workers: int,
    fresh: bool = False,
    budget: float = 4.0,
) -> list[PageOutcome]:
    hints = chapter_hints(source)
    out_dir = REPO_ROOT / "data" / "ocr_pages" / source.slug
    out_dir.mkdir(parents=True, exist_ok=True)

    outcomes: list[PageOutcome] = []
    total_cost = 0.0
    lock = threading.Lock()

    def work(page: int) -> PageOutcome:
        nonlocal total_cost
        image = get_page_image(source.pdf_path, page)
        prompt = build_prompt(
            source=source.title,
            page_number=page,
            chapter_hint=hints.get(page, source.default_chapter),
        )
        try:
            result = _retry(
                client,
                image,
                prompt,
                model=client.settings.model,
                use_cache=not fresh,
            )
        except Exception as primary_error:  # noqa: BLE001
            try:
                result = _retry(
                    client,
                    image,
                    prompt,
                    model=client.settings.escalation_model,
                    attempts=1,
                    use_cache=not fresh,
                )
            except Exception as escalation_error:  # noqa: BLE001
                return PageOutcome(
                    source.slug,
                    page,
                    client.settings.model,
                    0,
                    0,
                    0.0,
                    False,
                    f"{primary_error}; escalation: {escalation_error}",
                )

        payload = {
            "source": source.slug,
            "page": page,
            "model": result.model,
            "cacheHit": result.cache_hit,
            "usage": asdict(result.usage),
            "costStandardUsd": result.cost_standard_usd,
            "costBatchUsd": result.cost_batch_usd,
            "issues": [asdict(issue) for issue in result.issues],
            "extraction": to_dict(result.page),
        }
        (out_dir / f"{page:04d}.json").write_text(
            json.dumps(payload, ensure_ascii=False, indent=2) + "\n",
            encoding="utf-8",
        )

        with lock:
            total_cost += result.cost_standard_usd
            if total_cost > budget:
                raise RuntimeError(f"budget exceeded: ${total_cost:.4f} > ${budget:.2f}")

        return PageOutcome(
            source.slug,
            page,
            result.model,
            len(result.page.questions),
            len(result.issues),
            result.cost_standard_usd,
            result.cache_hit,
        )

    with ThreadPoolExecutor(max_workers=workers) as pool:
        futures = {pool.submit(work, page): page for page in source.question_pages}
        for future in as_completed(futures):
            outcome = future.result()
            outcomes.append(outcome)
            status = "cache" if outcome.cache_hit else "api"
            print(
                f"{source.slug} p{outcome.page:02d}: {outcome.questions:2d} q "
                f"{status} ${outcome.cost_usd:.4f}"
                + (f" ERROR {outcome.error}" if outcome.error else ""),
                flush=True,
            )

    outcomes.sort(key=lambda item: item.page)
    return outcomes


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--workers", type=int, default=6)
    parser.add_argument("--fresh", action="store_true", help="ignore response cache")
    parser.add_argument("--budget", type=float, default=4.0)
    parser.add_argument("--source", action="append", dest="sources")
    args = parser.parse_args()

    settings = load_settings()
    client = OcrClient(settings)
    selected = [
        source
        for source in SOURCES
        if not args.sources or source.slug in set(args.sources)
    ]

    all_outcomes: list[PageOutcome] = []
    for source in selected:
        print(f"=== {source.slug}: {len(source.question_pages)} pages", flush=True)
        outcomes = extract_source(
            source,
            client,
            workers=args.workers,
            fresh=args.fresh,
            budget=args.budget,
        )
        all_outcomes.extend(outcomes)

    manifest = {
        "model": settings.model,
        "escalationModel": settings.escalation_model,
        "pages": len(all_outcomes),
        "questions": sum(outcome.questions for outcome in all_outcomes),
        "issues": sum(outcome.issues for outcome in all_outcomes),
        "errors": sum(1 for outcome in all_outcomes if outcome.error),
        "costStandardUsd": round(sum(outcome.cost_usd for outcome in all_outcomes), 6),
        "outcomes": [asdict(outcome) for outcome in all_outcomes],
    }
    (REPO_ROOT / "data" / "ocr_pages" / "manifest.json").write_text(
        json.dumps(manifest, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    print(
        f"TOTAL pages={manifest['pages']} questions={manifest['questions']} "
        f"issues={manifest['issues']} errors={manifest['errors']} "
        f"cost=${manifest['costStandardUsd']:.4f}",
        flush=True,
    )
    return 0 if manifest["errors"] == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
