from tools.content.taxonomy import normalize_chapter


def test_canonical_aliases():
    assert normalize_chapter("U&D, ERRORS & VECTORS").slug == "units"
    assert normalize_chapter("Work Power Energy & Circular Motion").slug == "work-power-energy"
    assert normalize_chapter("Thermodynamics & KTG").slug == "ktg"
    assert normalize_chapter("Moving Charges & MEC").slug == "magnetism"
    assert normalize_chapter("Properties of Solids").slug == "solids"


def test_rank_booster_chapters():
    assert normalize_chapter("WEP, COM & Collision", kind="rank_booster").slug == (
        "wpe-com-collision"
    )
    assert normalize_chapter(
        "Work, Energy, Power, COM & Collision", kind="rank_booster"
    ).slug == "wpe-com-collision"
    assert normalize_chapter("Modern Physics Part 1", kind="rank_booster").slug == (
        "modern-1"
    )
    assert normalize_chapter("Solids & Fluids", kind="rank_booster").slug == (
        "solids-fluids"
    )


def test_unclassified_fallback():
    chapter = normalize_chapter("Some New Topic")
    assert chapter.slug == "some-new-topic"
    assert chapter.display == "Some New Topic"
