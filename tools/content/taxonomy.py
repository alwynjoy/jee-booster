"""Canonical Physics chapter taxonomy and alias normalization."""

from __future__ import annotations

import re
from dataclasses import dataclass


@dataclass(frozen=True)
class Chapter:
    display: str
    slug: str
    subject: str = "phy"


PHYSICS_CHAPTERS: tuple[Chapter, ...] = (
    Chapter("Units & Measurement", "units"),
    Chapter("Kinematics", "kinematics"),
    Chapter("Laws of Motion", "laws-of-motion"),
    Chapter("Work Power Energy", "work-power-energy"),
    Chapter("COM & Collision", "com-collision"),
    Chapter("Rotational Motion", "rotational-motion"),
    Chapter("Gravitation", "gravitation"),
    Chapter("Mechanical Properties of Solids", "solids"),
    Chapter("Fluid Mechanics", "fluids"),
    Chapter("Simple Harmonic Motion", "shm"),
    Chapter("Thermal Properties", "thermal"),
    Chapter("KTG & Thermodynamics", "ktg"),
    Chapter("Waves", "waves"),
    Chapter("Electrostatics", "electrostatics"),
    Chapter("Capacitors", "capacitors"),
    Chapter("Current Electricity", "current"),
    Chapter("Moving Charges & Magnetism", "magnetism"),
    Chapter("Electromagnetic Induction", "emi"),
    Chapter("Alternating Current", "ac"),
    Chapter("Ray Optics", "ray-optics"),
    Chapter("Wave Optics", "wave-optics"),
    Chapter("EM Waves", "em-waves"),
    Chapter("Semiconductors", "semiconductors"),
    Chapter("Modern Physics", "modern-physics"),
    Chapter("Experimental Skills", "experimental-skills"),
)

RANK_BOOSTER_CHAPTERS: tuple[Chapter, ...] = (
    Chapter("Kinematics", "kinematics"),
    Chapter("Laws of Motion", "laws-of-motion"),
    Chapter("WEP, COM & Collision", "wpe-com-collision"),
    Chapter("Rotational Motion", "rotational-motion"),
    Chapter("Gravitation", "gravitation"),
    Chapter("Solids & Fluids", "solids-fluids"),
    Chapter("SHM & Wave Motion", "shm-waves"),
    Chapter("Thermal Properties & Heat Transfer", "thermal"),
    Chapter("KTG & Thermodynamics", "ktg"),
    Chapter("Electrostatics", "electrostatics"),
    Chapter("Capacitors", "capacitors"),
    Chapter("Current Electricity", "current"),
    Chapter("Moving Charges & MEC", "magnetism"),
    Chapter("Ray Optics", "ray-optics"),
    Chapter("Modern Physics Part 1", "modern-1"),
    Chapter("Modern Physics Part 2", "modern-2"),
)

ALIASES: dict[str, str] = {
    # C1 / C2-C9 variants
    "units dimensions errors vectors": "units",
    "units dimensions errors and vectors": "units",
    "units dimensions and errors": "units",
    "u and d errors and vectors": "units",
    "units dimensions errors": "units",
    "units and measurement": "units",
    "work energy power": "work-power-energy",
    "work power energy": "work-power-energy",
    "work energy power circular motion": "work-power-energy",
    "work power energy circular motion": "work-power-energy",
    "com collision": "com-collision",
    "com collision rotation": "com-collision",
    "com collision and rotation": "com-collision",
    "com collisions rotation": "com-collision",
    "centre of mass collision": "com-collision",
    "work power energy and circular motion": "work-power-energy",
    "work energy power and circular motion": "work-power-energy",
    "moving charges mec and magnetism": "magnetism",
    "moving charges and magnetism": "magnetism",
    "solids and fluids": "solids-fluids",
    "shm and wave motion": "shm-waves",
    "rotational motion": "rotational-motion",
    "rotation": "rotational-motion",
    "properties of solids": "solids",
    "mechanical properties of solids": "solids",
    "fluid mechanics": "fluids",
    "solids fluids": "solids-fluids",
    "simple harmonic motion": "shm",
    "shm": "shm",
    "shm wave motion": "shm-waves",
    "shm waves": "shm-waves",
    "thermal properties": "thermal",
    "thermal properties heat transfer": "thermal",
    "thermal properties and heat transfer": "thermal",
    "ktg thermodynamics": "ktg",
    "thermodynamics ktg": "ktg",
    "thermodynamics and ktg": "ktg",
    "ktg and thermodynamics": "ktg",
    "wave motion": "waves",
    "waves": "waves",
    "electrostatics": "electrostatics",
    "capacitors": "capacitors",
    "current electricity": "current",
    "moving charges mec magnetism": "magnetism",
    "moving charges magnetism": "magnetism",
    "moving charges mec": "magnetism",
    "magnetic effects of current and magnetism": "magnetism",
    "electromagnetic induction": "emi",
    "emi": "emi",
    "alternating current": "ac",
    "ac": "ac",
    "ray optics": "ray-optics",
    "wave optics": "wave-optics",
    "em waves": "em-waves",
    "electromagnetic waves": "em-waves",
    "semiconductors": "semiconductors",
    "semiconductor electronics": "semiconductors",
    "modern physics": "modern-physics",
    "modern physics part 1": "modern-physics",
    "modern physics part 2": "modern-physics",
    "experiments instruments": "experimental-skills",
    "experiments and instruments": "experimental-skills",
    "experimental skills": "experimental-skills",
    "circuits": "circuits",
    "circuit questions": "circuits",
    "wep com collision": "wpe-com-collision",
    "work energy power com collision": "wpe-com-collision",
    "work energy power com and collision": "wpe-com-collision",
    "moving charges and magnetism mec": "magnetism",
    "moving charges magnetism mec": "magnetism",
    "work energy power com collision": "wpe-com-collision",
}

_BY_SLUG = {chapter.slug: chapter for chapter in PHYSICS_CHAPTERS}
_RANK_BY_SLUG = {chapter.slug: chapter for chapter in RANK_BOOSTER_CHAPTERS}


def normalize_key(value: str) -> str:
    value = value.lower().replace("&", " and ")
    value = re.sub(r"[^a-z0-9]+", " ", value)
    return re.sub(r"\s+", " ", value).strip()


def normalize_chapter(raw: str, *, kind: str = "", default: str = "") -> Chapter:
    text = raw.strip() or default
    key = normalize_key(text)

    if kind == "rank_booster":
        for chapter in RANK_BOOSTER_CHAPTERS:
            if key == normalize_key(chapter.display):
                return chapter
        if key in ALIASES and ALIASES[key] in _RANK_BY_SLUG:
            return _RANK_BY_SLUG[ALIASES[key]]

    if key in ALIASES:
        slug = ALIASES[key]
        return _BY_SLUG.get(slug) or _RANK_BY_SLUG.get(slug) or Chapter(text, slug)

    # Exact canonical display match.
    for chapter in PHYSICS_CHAPTERS:
        if key == normalize_key(chapter.display):
            return chapter
    for chapter in RANK_BOOSTER_CHAPTERS:
        if key == normalize_key(chapter.display):
            return chapter

    # Common prefix/contains fallback, longest match first.
    for chapter in sorted(
        [*PHYSICS_CHAPTERS, *RANK_BOOSTER_CHAPTERS],
        key=lambda item: len(item.display),
        reverse=True,
    ):
        if normalize_key(chapter.display) in key:
            return chapter

    slug = re.sub(r"[^a-z0-9]+", "-", key).strip("-") or "unclassified"
    return Chapter(text or "Unclassified", slug)
