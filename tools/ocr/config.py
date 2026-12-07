"""Build-time OCR configuration.

The desktop app never reads this file. It is used only by the Python content
pipeline.
"""

from __future__ import annotations

import os
from dataclasses import dataclass
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]


@dataclass(frozen=True)
class ModelPricing:
    input_per_million: float
    output_per_million: float


PRICING: dict[str, ModelPricing] = {
    "gpt-6-luna": ModelPricing(0.10, 0.50),
    "gpt-6.1-terra": ModelPricing(1.00, 5.00),
    "gpt-5-mini": ModelPricing(0.25, 2.00),
    "gpt-5-nano": ModelPricing(0.05, 0.40),
    "gpt-4.1-mini": ModelPricing(0.40, 1.60),
    "gpt-4.1": ModelPricing(2.00, 8.00),
}


@dataclass(frozen=True)
class Settings:
    api_key: str
    model: str
    escalation_model: str
    use_batch: bool
    dpi: int = 150
    max_output_tokens: int = 8000
    prompt_version: str = "p2-v1"


@dataclass(frozen=True)
class Usage:
    input_tokens: int
    output_tokens: int
    reasoning_tokens: int = 0


def _parse_env(path: Path) -> dict[str, str]:
    values: dict[str, str] = {}
    if not path.exists():
        return values
    for raw_line in path.read_text(encoding="utf-8").splitlines():
        line = raw_line.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        key, value = line.split("=", 1)
        values[key.strip()] = value.strip().strip('"').strip("'")
    return values


def load_settings(env_path: Path | None = None) -> Settings:
    env = _parse_env(env_path or REPO_ROOT / ".env")

    api_key = env.get("OPENAI_API_KEY") or os.environ.get("OPENAI_API_KEY", "")
    if not api_key:
        raise ValueError(
            "OPENAI_API_KEY is missing. Add it to the repository root .env."
        )

    return Settings(
        api_key=api_key,
        model=env.get("OPENAI_MODEL", "gpt-6-luna"),
        escalation_model=env.get("OPENAI_ESCALATION_MODEL", "gpt-6.1-terra"),
        use_batch=env.get("OPENAI_USE_BATCH", "true").lower() == "true",
    )


def estimate_cost(model: str, usage: Usage, *, batch: bool = False) -> float:
    """Estimate USD cost for a response.

    Cache-write surcharges are ignored; add a safety margin when projecting
    full-run costs instead of treating this as an invoice.
    """
    pricing = PRICING.get(model)
    if pricing is None:
        return 0.0
    cost = (
        usage.input_tokens * pricing.input_per_million
        + usage.output_tokens * pricing.output_per_million
    ) / 1_000_000
    return cost * (0.5 if batch else 1.0)
