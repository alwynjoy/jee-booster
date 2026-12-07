"""OpenAI Responses API client with validation and response caching."""

from __future__ import annotations

import json
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from openai import OpenAI

from tools.ocr.config import REPO_ROOT, Settings, Usage, estimate_cost
from tools.ocr.prompt import PROMPT_VERSION, SYSTEM_PROMPT
from tools.ocr.render import PageImage
from tools.ocr.schema import (
    PAGE_SCHEMA,
    PageExtraction,
    ValidationIssue,
    from_dict,
    validate_page,
)


class OcrError(RuntimeError):
    """Raised when OCR response cannot be parsed or validated as JSON."""


@dataclass(frozen=True)
class ExtractionResult:
    model: str
    page_sha256: str
    usage: Usage
    cost_standard_usd: float
    cost_batch_usd: float
    page: PageExtraction
    issues: list[ValidationIssue]
    raw_text: str
    cache_hit: bool = False


def _extract_usage(response: Any) -> Usage:
    usage = getattr(response, "usage", None)
    if usage is None:
        return Usage(0, 0)
    details = getattr(usage, "output_tokens_details", None)
    reasoning = getattr(details, "reasoning_tokens", 0) if details else 0
    return Usage(
        input_tokens=int(getattr(usage, "input_tokens", 0) or 0),
        output_tokens=int(getattr(usage, "output_tokens", 0) or 0),
        reasoning_tokens=int(reasoning or 0),
    )


def _parse_json_text(text: str) -> dict[str, Any]:
    cleaned = text.strip()
    if cleaned.startswith("```"):
        cleaned = cleaned.removeprefix("```json").removeprefix("```").strip()
        if cleaned.endswith("```"):
            cleaned = cleaned[:-3].strip()
    try:
        payload = json.loads(cleaned)
    except json.JSONDecodeError as error:
        raise OcrError(f"model did not return valid JSON: {error}") from error
    if not isinstance(payload, dict):
        raise OcrError("model returned JSON that is not an object")
    return payload


class OcrClient:
    def __init__(
        self,
        settings: Settings,
        *,
        client: Any | None = None,
        cache_root: Path | None = None,
    ) -> None:
        self.settings = settings
        self.client = client or OpenAI(api_key=settings.api_key)
        self.cache_root = cache_root or (REPO_ROOT / "data" / "ocr_cache")

    def _cache_path(self, model: str, page_sha256: str) -> Path:
        return (
            self.cache_root
            / "responses"
            / model
            / PROMPT_VERSION
            / page_sha256[:2]
            / f"{page_sha256}.json"
        )

    def extract_page(
        self,
        image: PageImage,
        prompt: str,
        *,
        model: str | None = None,
        use_cache: bool = True,
    ) -> ExtractionResult:
        model = model or self.settings.model
        cache_path = self._cache_path(model, image.sha256)

        if use_cache and cache_path.exists():
            cached = json.loads(cache_path.read_text(encoding="utf-8"))
            page = from_dict(cached["payload"])
            usage = Usage(**cached["usage"])
            return ExtractionResult(
                model=model,
                page_sha256=image.sha256,
                usage=usage,
                cost_standard_usd=estimate_cost(model, usage),
                cost_batch_usd=estimate_cost(model, usage, batch=True),
                page=page,
                issues=validate_page(page),
                raw_text=cached.get("rawText", ""),
                cache_hit=True,
            )

        response = self.client.responses.create(
            model=model,
            reasoning={"effort": "none"},
            instructions=SYSTEM_PROMPT,
            input=[
                {
                    "role": "user",
                    "content": [
                        {"type": "input_text", "text": prompt},
                        {
                            "type": "input_image",
                            "image_url": image.data_url(),
                            "detail": "high",
                        },
                    ],
                }
            ],
            text={
                "format": {
                    "type": "json_schema",
                    "name": "jee_page_extraction",
                    "schema": PAGE_SCHEMA,
                    "strict": True,
                }
            },
            max_output_tokens=self.settings.max_output_tokens,
            store=False,
        )

        raw_text = response.output_text
        payload = _parse_json_text(raw_text)
        page = from_dict(payload)
        usage = _extract_usage(response)

        if use_cache:
            cache_path.parent.mkdir(parents=True, exist_ok=True)
            cache_path.write_text(
                json.dumps(
                    {
                        "model": model,
                        "usage": {
                            "input_tokens": usage.input_tokens,
                            "output_tokens": usage.output_tokens,
                            "reasoning_tokens": usage.reasoning_tokens,
                        },
                        "payload": payload,
                        "rawText": raw_text,
                    },
                    ensure_ascii=False,
                    indent=2,
                )
                + "\n",
                encoding="utf-8",
            )

        return ExtractionResult(
            model=model,
            page_sha256=image.sha256,
            usage=usage,
            cost_standard_usd=estimate_cost(model, usage),
            cost_batch_usd=estimate_cost(model, usage, batch=True),
            page=page,
            issues=validate_page(page),
            raw_text=raw_text,
        )
