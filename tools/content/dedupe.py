"""Text-based cross-PDF duplicate detection for the P3 dataset."""

from __future__ import annotations

import hashlib
import re
from dataclasses import dataclass, field
from typing import Iterable

TOKEN_RE = re.compile(r"[a-z0-9]+")
NUMBER_RE = re.compile(r"-?\d+(?:\.\d+)?")
LATEX_CMD_RE = re.compile(r"\\[a-zA-Z]+")


def normalize_text(text: str) -> str:
    text = text.lower()
    text = LATEX_CMD_RE.sub(" ", text)
    text = text.replace("$", " ").replace("{", " ").replace("}", " ")
    text = re.sub(r"[^a-z0-9]+", " ", text)
    return re.sub(r"\s+", " ", text).strip()


def tokens(text: str) -> set[str]:
    return set(TOKEN_RE.findall(normalize_text(text)))


def numeric_signature(question: dict) -> tuple[str, ...]:
    options = question.get("options") or {}
    text = " ".join(
        [
            question.get("stem_md", ""),
            options.get("A", ""),
            options.get("B", ""),
            options.get("C", ""),
            options.get("D", ""),
        ]
    )
    return tuple(sorted(NUMBER_RE.findall(text)))


def content_hash(question: dict) -> str:
    options = question.get("options") or {}
    answer = question.get("answer") or {}
    raw = "|".join(
        [
            normalize_text(question.get("stem_md", "")),
            normalize_text(options.get("A", "")),
            normalize_text(options.get("B", "")),
            normalize_text(options.get("C", "")),
            normalize_text(options.get("D", "")),
            str(answer.get("kind", "")),
            str(answer.get("letters", "")),
            str(answer.get("exact", "")),
        ]
    )
    return hashlib.sha256(raw.encode("utf-8")).hexdigest()


def jaccard(left: set[str], right: set[str]) -> float:
    if not left or not right:
        return 0.0
    return len(left & right) / len(left | right)


@dataclass
class DuplicateCluster:
    id: str
    canonical_id: str
    member_ids: list[str]
    score: float


@dataclass
class DedupeResult:
    clusters: list[DuplicateCluster] = field(default_factory=list)
    duplicate_of: dict[str, str] = field(default_factory=dict)
    content_hashes: dict[str, str] = field(default_factory=dict)


def _canonical_rank(question: dict) -> tuple:
    status = question.get("ocr_status")
    return (
        1 if status == "ok" else 0,
        1 if question.get("test_eligible") else 0,
        1 if question.get("solution_md") else 0,
        -int(question.get("year") or 9999),
        question.get("id", ""),
    )


def find_duplicates(questions: list[dict]) -> DedupeResult:
    """Cluster exact and near-duplicate questions.

    Questions are blocked by subject to keep the comparison manageable. Within
    a subject, near-duplicates require high token Jaccard similarity and a
    matching answer signature.
    """
    result = DedupeResult()
    by_subject: dict[str, list[dict]] = {}
    for question in questions:
        result.content_hashes[question["id"]] = content_hash(question)
        by_subject.setdefault(question.get("subject", "Physics"), []).append(question)

    cluster_counter = 0
    for subject_questions in by_subject.values():
        exact: dict[str, list[dict]] = {}
        for question in subject_questions:
            exact.setdefault(result.content_hashes[question["id"]], []).append(question)

        clusters: list[list[dict]] = []
        for group in exact.values():
            if len(group) > 1:
                clusters.append(group)

        # Near-duplicate comparisons, skipping pairs already in an exact cluster.
        assigned: dict[str, str] = {}
        for group in clusters:
            canonical = max(group, key=_canonical_rank)
            for question in group:
                assigned[question["id"]] = canonical["id"]

        token_cache = {
            question["id"]: tokens(question.get("stem_md", ""))
            for question in subject_questions
        }
        number_cache = {
            question["id"]: numeric_signature(question)
            for question in subject_questions
        }
        for index, left in enumerate(subject_questions):
            if left["id"] in assigned:
                continue
            left_tokens = token_cache[left["id"]]
            for right in subject_questions[index + 1 :]:
                if right["id"] in assigned:
                    continue
                if len(left_tokens) < 18 or len(token_cache[right["id"]]) < 18:
                    continue
                if (left.get("answer") or {}).get("kind") != (
                    right.get("answer") or {}
                ).get("kind"):
                    continue
                if number_cache[left["id"]] != number_cache[right["id"]]:
                    continue
                score = jaccard(left_tokens, token_cache[right["id"]])
                threshold = 0.92 if min(len(left_tokens), len(token_cache[right["id"]])) >= 30 else 0.96
                if score >= threshold:
                    canonical = max((left, right), key=_canonical_rank)
                    duplicate = right if canonical is left else left
                    assigned[duplicate["id"]] = canonical["id"]
                    break

        for duplicate_id, canonical_id in assigned.items():
            if duplicate_id == canonical_id:
                continue
            result.duplicate_of[duplicate_id] = canonical_id
            question = next(q for q in subject_questions if q["id"] == duplicate_id)
            question["duplicate_of"] = canonical_id
            question["test_eligible"] = False
            question["practice_eligible"] = True

        # Build explicit clusters from the canonical map.
        grouped: dict[str, list[str]] = {}
        for member_id, canonical_id in assigned.items():
            grouped.setdefault(canonical_id, []).append(member_id)
        for canonical_id, members in grouped.items():
            if len(members) <= 1:
                continue
            cluster_counter += 1
            scores = [
                jaccard(
                    token_cache[canonical_id],
                    token_cache[member],
                )
                for member in members
                if member != canonical_id
            ]
            result.clusters.append(
                DuplicateCluster(
                    id=f"dup-{cluster_counter:04d}",
                    canonical_id=canonical_id,
                    member_ids=sorted(members),
                    score=round(max(scores, default=1.0), 4),
                )
            )

    return result


def apply_duplicate_report(questions: Iterable[dict], result: DedupeResult) -> None:
    """Attach duplicate ids to question dicts in place."""
    cluster_by_question = {}
    for cluster in result.clusters:
        for member in cluster.member_ids:
            cluster_by_question[member] = cluster.id
    for question in questions:
        question["content_hash"] = result.content_hashes.get(question["id"], "")
        question["duplicate_cluster_id"] = cluster_by_question.get(question["id"])
        if question["id"] in result.duplicate_of:
            question["duplicate_of"] = result.duplicate_of[question["id"]]
            question["test_eligible"] = False
