from tools.ocr.prompt import PROMPT_VERSION, build_prompt


def test_prompt_contains_critical_rules():
    prompt = build_prompt(
        source="Challenge 7.pdf",
        page_number=4,
        chapter_hint="Kinematics",
    )
    assert "Kinematics" in prompt
    assert "LaTeX" in prompt
    assert "Ignore watermarks" in prompt
    assert "combine all its parts" in prompt
    assert PROMPT_VERSION == "p2-v2-multisubject"


def test_chemistry_prompt_has_mhchem_rules():
    prompt = build_prompt(subject="Chemistry", chapter_hint="Chemical Kinetics")
    assert "mhchem" in prompt
    assert "\\ce{" in prompt
    assert "organic structures" in prompt


def test_mathematics_prompt_has_matrix_rules():
    prompt = build_prompt(subject="Mathematics", chapter_hint="Matrices")
    assert "matrices" in prompt
    assert "integrals" in prompt
