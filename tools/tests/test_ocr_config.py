from __future__ import annotations

import pytest

from tools.ocr.config import Usage, estimate_cost, load_settings


def test_load_settings_from_env_file(tmp_path):
    env = tmp_path / ".env"
    env.write_text(
        "OPENAI_API_KEY=test\n"
        "OPENAI_MODEL=gpt-6-luna\n"
        "OPENAI_ESCALATION_MODEL=gpt-6.1-terra\n"
        "OPENAI_USE_BATCH=true\n"
    )
    settings = load_settings(env)
    assert settings.api_key == "test"
    assert settings.model == "gpt-6-luna"
    assert settings.escalation_model == "gpt-6.1-terra"
    assert settings.use_batch is True


def test_missing_key_raises(tmp_path):
    env = tmp_path / ".env"
    env.write_text("OPENAI_MODEL=gpt-6-luna\n")
    with pytest.raises(ValueError):
        load_settings(env)


def test_estimate_cost():
    usage = Usage(input_tokens=1_000_000, output_tokens=1_000_000)
    assert estimate_cost("gpt-6-luna", usage) == pytest.approx(0.60)
    assert estimate_cost("gpt-6-luna", usage, batch=True) == pytest.approx(0.30)
    assert estimate_cost("gpt-6.1-terra", usage) == pytest.approx(6.00)
    assert estimate_cost("unknown-model", usage) == 0.0
