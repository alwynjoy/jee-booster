from __future__ import annotations

import json
from dataclasses import dataclass
from pathlib import Path

import pytest

from tools.ocr.client import OcrClient, OcrError
from tools.ocr.config import Settings
from tools.ocr.render import PageImage


@dataclass
class FakeUsage:
    input_tokens: int = 1000
    output_tokens: int = 500
    output_tokens_details: object = None


@dataclass
class FakeDetails:
    reasoning_tokens: int = 0


class FakeResponse:
    def __init__(self, text: str):
        self.output_text = text
        self.usage = FakeUsage(output_tokens_details=FakeDetails())


class FakeResponses:
    def __init__(self, text: str):
        self.text = text
        self.calls = []

    def create(self, **kwargs):
        self.calls.append(kwargs)
        return FakeResponse(self.text)


class FakeClient:
    def __init__(self, text: str):
        self.responses = FakeResponses(text)


def settings() -> Settings:
    return Settings(
        api_key="test-key",
        model="gpt-6-luna",
        escalation_model="gpt-6.1-terra",
        use_batch=True,
    )


def image() -> PageImage:
    return PageImage(
        pdf_path=Path("sample.pdf"),
        page_number=1,
        dpi=150,
        jpeg=b"\xff\xd8\xff\xd9",
        width=100,
        height=150,
        sha256="a" * 64,
    )


def payload() -> str:
    return json.dumps(
        {
            "questions": [
                {
                    "number": 1,
                    "chapter": "Kinematics",
                    "type": "mcq",
                    "stem_md": "A particle moves with $v=2t$.",
                    "options": {"A": "1", "B": "2", "C": "3", "D": "4"},
                    "figures": [],
                    "regions": [],
                    "notes": "",
                }
            ]
        }
    )


def test_extract_page_and_cache(tmp_path):
    fake = FakeClient(payload())
    client = OcrClient(settings(), client=fake, cache_root=tmp_path)

    first = client.extract_page(image(), "prompt")
    assert first.model == "gpt-6-luna"
    assert first.cache_hit is False
    assert first.page.questions[0].number == 1
    assert first.issues == []
    assert first.cost_standard_usd > 0
    assert first.cost_batch_usd < first.cost_standard_usd

    request = fake.responses.calls[0]
    assert request["text"]["format"]["type"] == "json_schema"
    assert request["reasoning"]["effort"] == "none"
    assert request["store"] is False

    second = client.extract_page(image(), "prompt")
    assert second.cache_hit is True
    assert len(fake.responses.calls) == 1


def test_invalid_json_raises_ocr_error(tmp_path):
    client = OcrClient(settings(), client=FakeClient("not json"), cache_root=tmp_path)
    with pytest.raises(OcrError):
        client.extract_page(image(), "prompt")


def test_markdown_fenced_json_is_accepted(tmp_path):
    fenced = f"```json\n{payload()}\n```"
    client = OcrClient(settings(), client=FakeClient(fenced), cache_root=tmp_path)
    result = client.extract_page(image(), "prompt")
    assert result.page.questions[0].chapter == "Kinematics"
