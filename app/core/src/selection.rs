use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};

use rusqlite::{Connection, params_from_iter};
use serde::{Deserialize, Serialize};

use crate::error::{CoreError, Result};
use crate::mode::{Mode, QuestionType};
use crate::scope::{Eligibility, Scope, scope_filters};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterWeight {
    pub chapter_id: String,
    pub weight: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterCount {
    pub chapter_id: String,
    pub count: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChapterAllocation {
    #[default]
    Equal,
    Weighted(Vec<ChapterWeight>),
    Manual(Vec<ChapterCount>),
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypeMix {
    pub mcq: f64,
    pub numerical: f64,
    pub msq: f64,
}

impl TypeMix {
    pub fn new(mcq: f64, numerical: f64, msq: f64) -> Self {
        Self {
            mcq,
            numerical,
            msq,
        }
    }

    fn weight(self, q_type: QuestionType) -> f64 {
        match q_type {
            QuestionType::Mcq => self.mcq,
            QuestionType::Numerical => self.numerical,
            QuestionType::Msq => self.msq,
        }
    }

    fn is_active(self) -> bool {
        [self.mcq, self.numerical, self.msq]
            .into_iter()
            .any(|weight| weight.is_finite() && weight > 0.0)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectionRequest {
    pub mode: Mode,
    pub scope: Scope,
    pub eligibility: Eligibility,
    pub count: usize,
    #[serde(default)]
    pub allocation: ChapterAllocation,
    #[serde(default)]
    pub type_mix: Option<TypeMix>,
    #[serde(default)]
    pub seed: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectedQuestion {
    pub id: String,
    pub subject_id: Option<String>,
    pub chapter_id: Option<String>,
    pub q_type: QuestionType,
    pub duplicate_cluster_id: Option<String>,
    pub effective_cycle: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterDistribution {
    pub chapter_id: String,
    pub weight: f64,
    pub available: usize,
    pub selected: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TypeDistribution {
    pub q_type: QuestionType,
    pub available: usize,
    pub selected: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SelectionWarning {
    NoEligible {
        requested: usize,
    },
    Capped {
        requested: usize,
        available: usize,
    },
    ChapterExhausted {
        chapter_id: String,
        ideal: usize,
        available: usize,
    },
    TypeShifted {
        q_type: QuestionType,
        ideal: usize,
        available: usize,
    },
    Underfilled {
        requested: usize,
        selected: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectionPlan {
    pub mode: Mode,
    pub requested: usize,
    pub selected_count: usize,
    pub eligible: usize,
    pub candidate_pool: usize,
    pub min_cycle: i64,
    pub chapters: Vec<ChapterDistribution>,
    pub types: Vec<TypeDistribution>,
    pub warnings: Vec<SelectionWarning>,
    pub questions: Vec<SelectedQuestion>,
}

#[derive(Debug, Clone)]
struct Candidate {
    id: String,
    chapter_id: Option<String>,
    q_type: QuestionType,
    duplicate_cluster_id: Option<String>,
    cycle: i64,
    last_seen_at: Option<String>,
    seen_in_other_mode: bool,
    other_last_seen_at: Option<String>,
}

impl Candidate {
    fn chapter_key(&self) -> String {
        self.chapter_id
            .clone()
            .unwrap_or_else(|| "unassigned".to_string())
    }
}

/// Build the min-cycle candidate pool for a request.
///
/// Non-canonical duplicates, ineligible questions, missing answers, removed
/// topics and same-mode active reservations are already filtered out.
fn candidates(conn: &Connection, request: &SelectionRequest) -> Result<Vec<Candidate>> {
    let filters = scope_filters(&request.scope, request.eligibility);
    let mode = request.mode.as_str();
    let reservation_clause = if request.mode.uses_reservations() {
        format!(
            "AND NOT EXISTS (
                SELECT 1 FROM attempt_questions aq
                JOIN attempts a ON a.id = aq.attempt_id
                WHERE aq.question_id = q.id
                  AND a.status = 'active'
                  AND a.mode = '{mode}'
            )"
        )
    } else {
        String::new()
    };

    let sql = format!(
        "SELECT q.id, q.chapter_id, q.type, q.duplicate_cluster_id,
                COALESCE(c.cycle, 0) AS effective_cycle,
                c.last_seen_at,
                EXISTS (
                    SELECT 1 FROM coverage other
                    WHERE other.question_id = q.id AND other.mode <> '{mode}'
                ) AS seen_in_other_mode,
                (
                    SELECT MAX(other.last_seen_at) FROM coverage other
                    WHERE other.question_id = q.id AND other.mode <> '{mode}'
                ) AS other_last_seen_at
         FROM questions q
         LEFT JOIN coverage c ON c.question_id = q.id AND c.mode = '{mode}'
         WHERE q.status = 'active'
           AND q.duplicate_of IS NULL
           AND EXISTS (SELECT 1 FROM question_answers a WHERE a.question_id = q.id)
           AND (
               q.origin <> 'user'
               OR EXISTS (
                   SELECT 1 FROM question_modes qm
                   WHERE qm.question_id = q.id AND qm.mode = '{mode}'
               )
           )
           {filters_sql}
           {reservation_clause}
         ORDER BY q.id",
        filters_sql = filters.sql
    );

    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(params_from_iter(filters.params.iter()), |row| {
        let type_text: String = row.get(2)?;
        let q_type = type_text.parse().map_err(|error: CoreError| {
            rusqlite::Error::FromSqlConversionFailure(
                2,
                rusqlite::types::Type::Text,
                Box::new(error),
            )
        })?;
        Ok(Candidate {
            id: row.get(0)?,
            chapter_id: row.get(1)?,
            q_type,
            duplicate_cluster_id: row.get(3)?,
            cycle: row.get(4)?,
            last_seen_at: row.get(5)?,
            seen_in_other_mode: row.get(6)?,
            other_last_seen_at: row.get(7)?,
        })
    })?;

    let mut candidates = Vec::new();
    for row in rows {
        candidates.push(row?);
    }
    Ok(candidates)
}

/// Deterministic pseudo-random tie-break. FNV-1a over the ID, then SplitMix64.
fn random_key(seed: u64, question_id: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64 ^ seed;
    for byte in question_id.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let mut mixed = hash.wrapping_add(0x9e37_79b9_7f4a_7c15);
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    mixed ^ (mixed >> 31)
}

fn compare_candidates(left: &Candidate, right: &Candidate, seed: u64) -> Ordering {
    left.seen_in_other_mode
        .cmp(&right.seen_in_other_mode)
        .then_with(|| left.other_last_seen_at.cmp(&right.other_last_seen_at))
        .then_with(|| left.last_seen_at.cmp(&right.last_seen_at))
        .then_with(|| random_key(seed, &left.id).cmp(&random_key(seed, &right.id)))
        .then_with(|| left.id.cmp(&right.id))
}

/// Keep at most one candidate per duplicate cluster, preferring the best order.
fn dedupe_clusters(mut pool: Vec<Candidate>, seed: u64) -> Vec<Candidate> {
    pool.sort_by(|left, right| compare_candidates(left, right, seed));
    let mut seen_clusters = HashSet::new();
    pool.retain(|candidate| match &candidate.duplicate_cluster_id {
        Some(cluster) => seen_clusters.insert(cluster.clone()),
        None => true,
    });
    pool
}

fn normalized_weights(weights: &[(String, f64)]) -> Vec<(String, f64)> {
    let mut combined: BTreeMap<String, f64> = BTreeMap::new();
    for (key, weight) in weights {
        if weight.is_finite() && *weight > 0.0 {
            *combined.entry(key.clone()).or_insert(0.0) += *weight;
        }
    }
    if combined.is_empty() {
        return Vec::new();
    }
    combined.into_iter().collect()
}

/// Largest-remainder apportionment with deterministic key tie-breaks.
pub(crate) fn largest_remainder(
    weights: &[(String, f64)],
    total: usize,
) -> BTreeMap<String, usize> {
    let weights = normalized_weights(weights);
    let mut result: BTreeMap<String, usize> = BTreeMap::new();
    if total == 0 || weights.is_empty() {
        return result;
    }

    let sum: f64 = weights.iter().map(|(_, weight)| *weight).sum();
    let mut assigned = 0_usize;
    let mut remainders: Vec<(String, f64)> = Vec::new();
    for (key, weight) in &weights {
        let raw = (*weight / sum) * total as f64;
        let floor = raw.floor() as usize;
        result.insert(key.clone(), floor);
        assigned += floor;
        remainders.push((key.clone(), raw - floor as f64));
    }

    remainders.sort_by(|left, right| {
        right
            .1
            .partial_cmp(&left.1)
            .unwrap_or(Ordering::Equal)
            .then_with(|| left.0.cmp(&right.0))
    });
    for (key, _) in remainders.into_iter().take(total.saturating_sub(assigned)) {
        *result.entry(key).or_insert(0) += 1;
    }
    result
}

/// Apportion `total` across weighted keys without exceeding capacity.
///
/// Quotas that cannot be met are redistributed to keys with spare capacity.
pub(crate) fn allocate_capped(
    weights: &[(String, f64)],
    total: usize,
    capacity: &HashMap<String, usize>,
) -> BTreeMap<String, usize> {
    let mut weights_map: HashMap<String, f64> = HashMap::new();
    for (key, weight) in normalized_weights(weights) {
        weights_map.insert(key, weight);
    }

    let mut keys: Vec<String> = weights_map.keys().cloned().collect();
    for (key, available) in capacity {
        if *available > 0 && !weights_map.contains_key(key) {
            keys.push(key.clone());
        }
    }
    keys.sort();
    keys.dedup();

    let mut result: BTreeMap<String, usize> = keys.iter().map(|key| (key.clone(), 0)).collect();
    let mut remaining = total;
    let mut active: Vec<String> = keys
        .into_iter()
        .filter(|key| capacity.get(key).copied().unwrap_or(0) > 0)
        .collect();

    while remaining > 0 && !active.is_empty() {
        let active_weights: Vec<(String, f64)> = active
            .iter()
            .map(|key| (key.clone(), weights_map.get(key).copied().unwrap_or(0.0)))
            .collect();
        let ideal = largest_remainder(&active_weights, remaining);
        let mut given = 0_usize;

        for (key, quota) in &ideal {
            let left = capacity
                .get(key)
                .copied()
                .unwrap_or(0)
                .saturating_sub(result.get(key).copied().unwrap_or(0));
            let take = (*quota).min(left);
            if take > 0 {
                *result.entry(key.clone()).or_insert(0) += take;
                given += take;
            }
            if take == left {
                active.retain(|active_key| active_key != key);
            }
        }

        if given == 0 {
            break;
        }
        remaining -= given;
    }

    result
}

fn chapter_weights(allocation: &ChapterAllocation, pool: &[Candidate]) -> Vec<(String, f64)> {
    match allocation {
        ChapterAllocation::Equal => {
            let mut chapters: BTreeMap<String, f64> = BTreeMap::new();
            for candidate in pool {
                chapters.insert(candidate.chapter_key(), 1.0);
            }
            chapters.into_iter().collect()
        }
        ChapterAllocation::Weighted(weights) => {
            let supplied: Vec<(String, f64)> = weights
                .iter()
                .map(|weight| (weight.chapter_id.clone(), weight.weight))
                .collect();
            let normalized = normalized_weights(&supplied);
            if normalized.is_empty() {
                chapter_weights(&ChapterAllocation::Equal, pool)
            } else {
                normalized
            }
        }
        ChapterAllocation::Manual(counts) => {
            let supplied: Vec<(String, f64)> = counts
                .iter()
                .filter(|entry| entry.count > 0)
                .map(|entry| (entry.chapter_id.clone(), entry.count as f64))
                .collect();
            let normalized = normalized_weights(&supplied);
            if normalized.is_empty() {
                chapter_weights(&ChapterAllocation::Equal, pool)
            } else {
                normalized
            }
        }
    }
}

fn capacity_by_chapter(pool: &[Candidate]) -> HashMap<String, usize> {
    let mut capacity: HashMap<String, usize> = HashMap::new();
    for candidate in pool {
        *capacity.entry(candidate.chapter_key()).or_insert(0) += 1;
    }
    capacity
}

fn capacity_by_type(pool: &[Candidate]) -> HashMap<String, usize> {
    let mut capacity: HashMap<String, usize> = HashMap::new();
    for candidate in pool {
        *capacity
            .entry(candidate.q_type.as_str().to_string())
            .or_insert(0) += 1;
    }
    capacity
}

fn type_key(q_type: QuestionType) -> String {
    q_type.as_str().to_string()
}

/// Select a min-cycle batch and return the distribution preview.
///
/// Coverage is not written here; callers persist the plan and call
/// `coverage::record_selected` on submission/reveal.
pub fn select(conn: &Connection, request: &SelectionRequest) -> Result<SelectionPlan> {
    if request.mode == Mode::Revision {
        return Err(CoreError::InvalidData(
            "revision mode does not use fresh-test selection".into(),
        ));
    }

    let eligible_candidates = candidates(conn, request)?;
    let eligible = eligible_candidates.len();
    let min_cycle = eligible_candidates
        .iter()
        .map(|candidate| candidate.cycle)
        .min()
        .unwrap_or(0);

    let pool: Vec<Candidate> = eligible_candidates
        .into_iter()
        .filter(|candidate| candidate.cycle == min_cycle)
        .collect();
    let pool = dedupe_clusters(pool, request.seed);
    let available = pool.len();

    let mut warnings = Vec::new();
    if available == 0 {
        warnings.push(SelectionWarning::NoEligible {
            requested: request.count,
        });
        return Ok(SelectionPlan {
            mode: request.mode,
            requested: request.count,
            selected_count: 0,
            eligible,
            candidate_pool: 0,
            min_cycle,
            chapters: Vec::new(),
            types: Vec::new(),
            warnings,
            questions: Vec::new(),
        });
    }
    if request.count > available {
        warnings.push(SelectionWarning::Capped {
            requested: request.count,
            available,
        });
    }
    let target = request.count.min(available);

    let weights = chapter_weights(&request.allocation, &pool);
    let chapter_capacity = capacity_by_chapter(&pool);
    let type_capacity = capacity_by_type(&pool);

    let mut chosen: Vec<usize> = Vec::new();
    let mut used: HashSet<usize> = HashSet::new();

    let active_mix = request.type_mix.filter(|mix| mix.is_active());
    if let Some(mix) = active_mix {
        let type_weights: Vec<(String, f64)> = QuestionType::ALL
            .into_iter()
            .map(|q_type| (type_key(q_type), mix.weight(q_type)))
            .collect();
        let ideal_types = largest_remainder(&type_weights, target);
        for q_type in QuestionType::ALL {
            let ideal = ideal_types.get(&type_key(q_type)).copied().unwrap_or(0);
            let capacity = type_capacity.get(&type_key(q_type)).copied().unwrap_or(0);
            if ideal > capacity {
                warnings.push(SelectionWarning::TypeShifted {
                    q_type,
                    ideal,
                    available: capacity,
                });
            }
        }

        let type_quota = allocate_capped(&type_weights, target, &type_capacity);
        for q_type in QuestionType::ALL {
            let quota = type_quota.get(&type_key(q_type)).copied().unwrap_or(0);
            if quota == 0 {
                continue;
            }
            let type_chapter_capacity: HashMap<String, usize> = pool
                .iter()
                .filter(|candidate| candidate.q_type == q_type)
                .fold(HashMap::new(), |mut capacity, candidate| {
                    *capacity.entry(candidate.chapter_key()).or_insert(0) += 1;
                    capacity
                });
            let chapter_quota = allocate_capped(&weights, quota, &type_chapter_capacity);

            let mut by_chapter_type: HashMap<String, Vec<usize>> = HashMap::new();
            for (index, candidate) in pool.iter().enumerate() {
                if candidate.q_type == q_type {
                    by_chapter_type
                        .entry(candidate.chapter_key())
                        .or_default()
                        .push(index);
                }
            }
            for (chapter_id, chapter_quota) in chapter_quota {
                if let Some(indices) = by_chapter_type.get(&chapter_id) {
                    for index in indices.iter().take(chapter_quota) {
                        if used.insert(*index) {
                            chosen.push(*index);
                        }
                    }
                }
            }
        }
    } else {
        let ideal_chapters = largest_remainder(&weights, target);
        for (chapter_id, ideal) in &ideal_chapters {
            let capacity = chapter_capacity.get(chapter_id).copied().unwrap_or(0);
            if *ideal > capacity {
                warnings.push(SelectionWarning::ChapterExhausted {
                    chapter_id: chapter_id.clone(),
                    ideal: *ideal,
                    available: capacity,
                });
            }
        }

        let chapter_quota = allocate_capped(&weights, target, &chapter_capacity);
        let mut by_chapter: HashMap<String, Vec<usize>> = HashMap::new();
        for (index, candidate) in pool.iter().enumerate() {
            by_chapter
                .entry(candidate.chapter_key())
                .or_default()
                .push(index);
        }
        for (chapter_id, quota) in chapter_quota {
            if let Some(indices) = by_chapter.get(&chapter_id) {
                for index in indices.iter().take(quota) {
                    if used.insert(*index) {
                        chosen.push(*index);
                    }
                }
            }
        }
    }

    // Defensive fill: cluster/capacity interactions should not leave gaps, but
    // never silently return fewer than the capped target if candidates remain.
    if chosen.len() < target {
        for (index, _) in pool.iter().enumerate() {
            if chosen.len() >= target {
                break;
            }
            if used.insert(index) {
                chosen.push(index);
            }
        }
        if chosen.len() < target {
            warnings.push(SelectionWarning::Underfilled {
                requested: target,
                selected: chosen.len(),
            });
        }
    }

    chosen.sort_by(|left, right| compare_candidates(&pool[*left], &pool[*right], request.seed));
    let selected_questions: Vec<SelectedQuestion> = chosen
        .iter()
        .map(|index| &pool[*index])
        .map(|candidate| SelectedQuestion {
            id: candidate.id.clone(),
            subject_id: request.scope.subject_id.clone(),
            chapter_id: candidate.chapter_id.clone(),
            q_type: candidate.q_type,
            duplicate_cluster_id: candidate.duplicate_cluster_id.clone(),
            effective_cycle: candidate.cycle,
        })
        .collect();

    let mut selected_by_chapter: HashMap<String, usize> = HashMap::new();
    let mut selected_by_type: HashMap<QuestionType, usize> = HashMap::new();
    for candidate in &selected_questions {
        let chapter_id = candidate
            .chapter_id
            .clone()
            .unwrap_or_else(|| "unassigned".to_string());
        *selected_by_chapter.entry(chapter_id).or_insert(0) += 1;
        *selected_by_type.entry(candidate.q_type).or_insert(0) += 1;
    }

    let weight_map: HashMap<String, f64> = weights.iter().cloned().collect();
    let mut chapter_ids: Vec<String> = chapter_capacity.keys().cloned().collect();
    for chapter_id in weight_map.keys() {
        if !chapter_ids.contains(chapter_id) {
            chapter_ids.push(chapter_id.clone());
        }
    }
    chapter_ids.sort();
    let chapters = chapter_ids
        .into_iter()
        .map(|chapter_id| ChapterDistribution {
            weight: weight_map.get(&chapter_id).copied().unwrap_or(0.0),
            available: chapter_capacity.get(&chapter_id).copied().unwrap_or(0),
            selected: selected_by_chapter.get(&chapter_id).copied().unwrap_or(0),
            chapter_id,
        })
        .collect();

    let mut type_ids: Vec<QuestionType> = QuestionType::ALL
        .into_iter()
        .filter(|q_type| {
            selected_by_type.get(q_type).copied().unwrap_or(0) > 0
                || type_capacity.get(&type_key(*q_type)).copied().unwrap_or(0) > 0
                || active_mix
                    .map(|mix| mix.weight(*q_type) > 0.0)
                    .unwrap_or(false)
        })
        .collect();
    type_ids.sort_by_key(|q_type| q_type.sort_order());
    let types = type_ids
        .into_iter()
        .map(|q_type| TypeDistribution {
            q_type,
            available: type_capacity.get(&type_key(q_type)).copied().unwrap_or(0),
            selected: selected_by_type.get(&q_type).copied().unwrap_or(0),
        })
        .collect();

    Ok(SelectionPlan {
        mode: request.mode,
        requested: request.count,
        selected_count: selected_questions.len(),
        eligible,
        candidate_pool: available,
        min_cycle,
        chapters,
        types,
        warnings,
        questions: selected_questions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn weights(entries: &[(&str, f64)]) -> Vec<(String, f64)> {
        entries
            .iter()
            .map(|(key, weight)| ((*key).to_string(), *weight))
            .collect()
    }

    #[test]
    fn largest_remainder_is_exact_and_deterministic() {
        let allocation = largest_remainder(&weights(&[("a", 1.0), ("b", 1.0), ("c", 1.0)]), 100);
        assert_eq!(allocation.values().sum::<usize>(), 100);
        assert_eq!(
            (allocation["a"], allocation["b"], allocation["c"]),
            (34, 33, 33)
        );
    }

    #[test]
    fn largest_remainder_handles_zero_sum_as_equal() {
        let allocation = largest_remainder(&weights(&[("a", 0.0), ("b", 0.0)]), 7);
        assert_eq!(allocation.values().sum::<usize>(), 0);
    }

    #[test]
    fn capped_allocation_redistributes_shortfalls() {
        let capacity = HashMap::from([
            ("a".to_string(), 1_usize),
            ("b".to_string(), 10_usize),
            ("c".to_string(), 10_usize),
        ]);
        let allocation = allocate_capped(
            &weights(&[("a", 5.0), ("b", 3.0), ("c", 2.0)]),
            10,
            &capacity,
        );
        assert_eq!(allocation["a"], 1);
        assert_eq!(allocation.values().sum::<usize>(), 10);
        assert!(allocation["b"] >= allocation["c"]);
    }

    #[test]
    fn capped_allocation_never_exceeds_total_capacity() {
        let capacity = HashMap::from([("a".to_string(), 1_usize), ("b".to_string(), 2_usize)]);
        let allocation = allocate_capped(&weights(&[("a", 1.0), ("b", 1.0)]), 10, &capacity);
        assert_eq!(allocation.values().sum::<usize>(), 3);
    }

    #[test]
    fn warnings_serialize_warning_fields_as_camel_case() {
        let type_warning = serde_json::to_value(SelectionWarning::TypeShifted {
            q_type: QuestionType::Numerical,
            ideal: 2,
            available: 1,
        })
        .unwrap();
        assert_eq!(type_warning["kind"], "typeShifted");
        assert_eq!(type_warning["qType"], "numerical");
        assert!(type_warning.get("q_type").is_none());

        let chapter_warning = serde_json::to_value(SelectionWarning::ChapterExhausted {
            chapter_id: "phy:kinematics".into(),
            ideal: 3,
            available: 1,
        })
        .unwrap();
        assert_eq!(chapter_warning["chapterId"], "phy:kinematics");
        assert!(chapter_warning.get("chapter_id").is_none());
    }

    #[test]
    fn random_tie_break_is_stable() {
        assert_eq!(random_key(42, "phy:c7:001"), random_key(42, "phy:c7:001"));
        assert_ne!(random_key(42, "phy:c7:001"), random_key(42, "phy:c7:002"));
    }

    mod database {
        use super::*;
        use crate::coverage::{coverage_rows, record_selected, reserve_questions};
        use crate::test_support::{
            add_active_attempt, add_coverage, add_question, fixture, scope, set_cluster,
            set_duplicate_of, set_eligibility,
        };

        fn request(count: usize, chapters: &[&str]) -> SelectionRequest {
            SelectionRequest {
                mode: Mode::Mini,
                scope: scope(chapters),
                eligibility: Eligibility::Test,
                count,
                allocation: ChapterAllocation::Equal,
                type_mix: None,
                seed: 7,
            }
        }

        fn add_mcq(conn: &Connection, id: &str, chapter: &str, qno: i64) {
            add_question(conn, id, chapter, QuestionType::Mcq, "phy:col2020", qno);
        }

        fn selected_ids(plan: &SelectionPlan) -> Vec<String> {
            plan.questions
                .iter()
                .map(|question| question.id.clone())
                .collect()
        }

        fn single_question() -> Connection {
            let conn = fixture();
            add_mcq(&conn, "phy:mechanics:001", "phy:mechanics", 1);
            conn
        }

        #[test]
        fn unseen_questions_come_before_seen_questions() {
            let conn = single_question();
            add_mcq(&conn, "phy:mechanics:002", "phy:mechanics", 2);
            add_coverage(
                &conn,
                "mini",
                "phy:mechanics:001",
                1,
                1,
                "2026-01-01 10:00:00",
            );

            let plan = select(&conn, &request(2, &["phy:mechanics"])).unwrap();
            assert_eq!(plan.min_cycle, 0);
            assert_eq!(plan.candidate_pool, 1);
            assert_eq!(plan.selected_count, 1);
            assert_eq!(selected_ids(&plan), vec!["phy:mechanics:002"]);
            assert!(matches!(
                plan.warnings.as_slice(),
                [SelectionWarning::Capped {
                    requested: 2,
                    available: 1
                }]
            ));
        }

        #[test]
        fn minimum_cycle_selection_advances_only_the_selected_rows() {
            let conn = fixture();
            for index in 1..=4 {
                add_mcq(
                    &conn,
                    &format!("phy:mechanics:00{index}"),
                    "phy:mechanics",
                    index,
                );
            }
            for index in 1..=3 {
                add_coverage(
                    &conn,
                    "mini",
                    &format!("phy:mechanics:00{index}"),
                    1,
                    1,
                    "2026-01-01 10:00:00",
                );
            }
            add_coverage(
                &conn,
                "mini",
                "phy:mechanics:004",
                2,
                2,
                "2026-01-02 10:00:00",
            );

            let plan = select(&conn, &request(2, &["phy:mechanics"])).unwrap();
            assert_eq!(plan.min_cycle, 1);
            assert_eq!(plan.candidate_pool, 3);
            assert_eq!(plan.selected_count, 2);

            record_selected(
                &conn,
                Mode::Mini,
                plan.min_cycle,
                &selected_ids(&plan),
                "2026-01-03 10:00:00",
            )
            .unwrap();
            let rows = coverage_rows(&conn, Mode::Mini).unwrap();
            let selected = selected_ids(&plan);
            for row in &rows {
                if selected.contains(&row.question_id) || row.question_id == "phy:mechanics:004" {
                    assert_eq!(row.cycle, 2);
                } else {
                    assert_eq!(row.cycle, 1, "unselected rows stay at min_cycle");
                }
            }

            let next = select(&conn, &request(1, &["phy:mechanics"])).unwrap();
            assert_eq!(next.min_cycle, 1);
            assert_eq!(next.candidate_pool, 1);
            assert!(!selected.contains(&next.questions[0].id));
        }

        #[test]
        fn exhausting_the_pool_starts_a_new_exposure_pass() {
            let conn = single_question();
            add_mcq(&conn, "phy:mechanics:002", "phy:mechanics", 2);

            let first = select(&conn, &request(1, &["phy:mechanics"])).unwrap();
            record_selected(
                &conn,
                Mode::Mini,
                first.min_cycle,
                &selected_ids(&first),
                "2026-01-01 10:00:00",
            )
            .unwrap();

            let second = select(&conn, &request(1, &["phy:mechanics"])).unwrap();
            assert_eq!(second.min_cycle, 0);
            record_selected(
                &conn,
                Mode::Mini,
                second.min_cycle,
                &selected_ids(&second),
                "2026-01-02 10:00:00",
            )
            .unwrap();

            let third = select(&conn, &request(1, &["phy:mechanics"])).unwrap();
            assert_eq!(third.min_cycle, 1);
            assert_eq!(third.selected_count, 1);
            assert_eq!(
                coverage_rows(&conn, Mode::Mini)
                    .unwrap()
                    .iter()
                    .map(|row| row.seen_count)
                    .sum::<i64>(),
                2
            );
        }

        #[test]
        fn rollover_preserves_history_and_least_recently_seen_order() {
            let conn = single_question();
            add_mcq(&conn, "phy:mechanics:002", "phy:mechanics", 2);
            add_coverage(
                &conn,
                "mini",
                "phy:mechanics:001",
                1,
                1,
                "2026-01-01 10:00:00",
            );
            add_coverage(
                &conn,
                "mini",
                "phy:mechanics:002",
                1,
                1,
                "2026-01-02 10:00:00",
            );

            let first = select(&conn, &request(1, &["phy:mechanics"])).unwrap();
            assert_eq!(selected_ids(&first), vec!["phy:mechanics:001"]);
            record_selected(
                &conn,
                Mode::Mini,
                first.min_cycle,
                &selected_ids(&first),
                "2026-01-03 10:00:00",
            )
            .unwrap();

            let row = coverage_rows(&conn, Mode::Mini)
                .unwrap()
                .into_iter()
                .find(|row| row.question_id == "phy:mechanics:001")
                .unwrap();
            assert_eq!(row.seen_count, 2);
            assert_eq!(row.first_seen_at.as_deref(), Some("2026-01-01 10:00:00"));
            assert_eq!(row.last_seen_at.as_deref(), Some("2026-01-03 10:00:00"));

            let second = select(&conn, &request(1, &["phy:mechanics"])).unwrap();
            assert_eq!(selected_ids(&second), vec!["phy:mechanics:002"]);
        }

        #[test]
        fn cross_mode_preference_puts_never_seen_elsewhere_first() {
            let conn = fixture();
            for index in 1..=3 {
                add_mcq(
                    &conn,
                    &format!("phy:mechanics:00{index}"),
                    "phy:mechanics",
                    index,
                );
                add_coverage(
                    &conn,
                    "mini",
                    &format!("phy:mechanics:00{index}"),
                    1,
                    1,
                    "2026-01-05 10:00:00",
                );
            }
            add_coverage(
                &conn,
                "chapter",
                "phy:mechanics:001",
                2,
                1,
                "2026-01-01 10:00:00",
            );
            add_coverage(
                &conn,
                "chapter",
                "phy:mechanics:003",
                2,
                1,
                "2026-01-02 10:00:00",
            );

            let plan = select(&conn, &request(2, &["phy:mechanics"])).unwrap();
            assert_eq!(
                selected_ids(&plan),
                vec!["phy:mechanics:002", "phy:mechanics:001"]
            );
        }

        #[test]
        fn cap_never_borrows_from_a_higher_cycle() {
            let conn = single_question();
            add_mcq(&conn, "phy:mechanics:002", "phy:mechanics", 2);
            add_coverage(
                &conn,
                "mini",
                "phy:mechanics:001",
                1,
                1,
                "2026-01-01 10:00:00",
            );
            add_coverage(
                &conn,
                "mini",
                "phy:mechanics:002",
                2,
                2,
                "2026-01-02 10:00:00",
            );

            let plan = select(&conn, &request(5, &["phy:mechanics"])).unwrap();
            assert_eq!(plan.selected_count, 1);
            assert_eq!(selected_ids(&plan), vec!["phy:mechanics:001"]);
            assert!(!selected_ids(&plan).contains(&"phy:mechanics:002".to_string()));
        }

        #[test]
        fn test_ineligible_questions_are_excluded_but_practice_can_use_them() {
            let conn = single_question();
            set_eligibility(&conn, "phy:mechanics:001", false, true);

            let test_plan = select(&conn, &request(1, &["phy:mechanics"])).unwrap();
            assert_eq!(test_plan.selected_count, 0);
            assert!(matches!(
                test_plan.warnings.as_slice(),
                [SelectionWarning::NoEligible { requested: 1 }]
            ));

            let mut practice = request(1, &["phy:mechanics"]);
            practice.mode = Mode::Practice;
            practice.eligibility = Eligibility::Practice;
            let practice_plan = select(&conn, &practice).unwrap();
            assert_eq!(selected_ids(&practice_plan), vec!["phy:mechanics:001"]);
        }

        #[test]
        fn questions_without_an_answer_are_excluded() {
            let conn = single_question();
            add_mcq(&conn, "phy:mechanics:002", "phy:mechanics", 2);
            conn.execute(
                "DELETE FROM question_answers WHERE question_id = 'phy:mechanics:002'",
                [],
            )
            .unwrap();

            let plan = select(&conn, &request(5, &["phy:mechanics"])).unwrap();
            assert_eq!(selected_ids(&plan), vec!["phy:mechanics:001"]);
            assert_eq!(plan.eligible, 1);
        }

        #[test]
        fn non_canonical_duplicates_are_excluded() {
            let conn = single_question();
            add_mcq(&conn, "phy:mechanics:002", "phy:mechanics", 2);
            set_duplicate_of(&conn, "phy:mechanics:002", "phy:mechanics:001");

            let plan = select(&conn, &request(2, &["phy:mechanics"])).unwrap();
            assert_eq!(selected_ids(&plan), vec!["phy:mechanics:001"]);
            assert_eq!(plan.eligible, 1);
        }

        #[test]
        fn never_selects_two_questions_from_one_cluster() {
            let conn = single_question();
            add_mcq(&conn, "phy:mechanics:002", "phy:mechanics", 2);
            add_mcq(&conn, "phy:mechanics:003", "phy:mechanics", 3);
            set_cluster(&conn, "phy:mechanics:001", "dup-1");
            set_cluster(&conn, "phy:mechanics:002", "dup-1");

            let plan = select(&conn, &request(2, &["phy:mechanics"])).unwrap();
            assert_eq!(plan.selected_count, 2);
            let clusters: Vec<_> = plan
                .questions
                .iter()
                .filter_map(|question| question.duplicate_cluster_id.clone())
                .collect();
            assert_eq!(clusters, vec!["dup-1".to_string()]);
        }

        #[test]
        fn removed_topics_and_removed_chapters_are_excluded() {
            let conn = fixture();
            add_mcq(&conn, "phy:mechanics:001", "phy:mechanics", 1);
            add_mcq(&conn, "phy:removed:001", "phy:removed", 2);
            add_mcq(&conn, "phy:optics:001", "phy:optics", 3);
            conn.execute(
                "INSERT INTO removed_topics (collection_id, qno, reason)
                 VALUES ('phy:col2020', 1, 'removed from syllabus')",
                [],
            )
            .unwrap();

            let chapters = ["phy:mechanics", "phy:removed", "phy:optics"];
            let mut request = request(5, &chapters);
            let plan = select(&conn, &request).unwrap();
            assert_eq!(selected_ids(&plan), vec!["phy:optics:001"]);

            request.scope.include_removed = true;
            let plan = select(&conn, &request).unwrap();
            assert_eq!(plan.selected_count, 3);
        }

        #[test]
        fn type_mix_is_applied_when_both_types_are_available() {
            let conn = fixture();
            for index in 1..=3 {
                add_mcq(
                    &conn,
                    &format!("phy:mechanics:00{index}"),
                    "phy:mechanics",
                    index,
                );
            }
            for index in 4..=5 {
                add_question(
                    &conn,
                    &format!("phy:mechanics:00{index}"),
                    "phy:mechanics",
                    QuestionType::Numerical,
                    "phy:col2020",
                    index,
                );
            }
            let mut request = request(5, &["phy:mechanics"]);
            request.type_mix = Some(TypeMix::new(0.6, 0.4, 0.0));

            let plan = select(&conn, &request).unwrap();
            assert_eq!(plan.selected_count, 5);
            let mcq = plan
                .types
                .iter()
                .find(|entry| entry.q_type == QuestionType::Mcq)
                .unwrap()
                .selected;
            let numerical = plan
                .types
                .iter()
                .find(|entry| entry.q_type == QuestionType::Numerical)
                .unwrap()
                .selected;
            assert_eq!((mcq, numerical), (3, 2));
            assert_eq!(
                plan.types.iter().map(|entry| entry.selected).sum::<usize>(),
                plan.selected_count
            );
            assert_eq!(
                plan.chapters
                    .iter()
                    .map(|chapter| chapter.selected)
                    .sum::<usize>(),
                plan.selected_count
            );
            assert_eq!(plan.questions.len(), plan.selected_count);
        }

        #[test]
        fn type_quota_shifts_when_one_type_exhausts() {
            let conn = fixture();
            for index in 1..=4 {
                add_mcq(
                    &conn,
                    &format!("phy:mechanics:00{index}"),
                    "phy:mechanics",
                    index,
                );
            }
            add_question(
                &conn,
                "phy:mechanics:005",
                "phy:mechanics",
                QuestionType::Numerical,
                "phy:col2020",
                5,
            );
            let mut request = request(4, &["phy:mechanics"]);
            request.type_mix = Some(TypeMix::new(0.5, 0.5, 0.0));

            let plan = select(&conn, &request).unwrap();
            assert_eq!(plan.selected_count, 4);
            let numerical = plan
                .types
                .iter()
                .find(|entry| entry.q_type == QuestionType::Numerical)
                .unwrap()
                .selected;
            assert_eq!(numerical, 1);
            assert!(plan.warnings.iter().any(|warning| matches!(
                warning,
                SelectionWarning::TypeShifted {
                    q_type: QuestionType::Numerical,
                    ..
                }
            )));
        }

        #[test]
        fn weighted_chapters_follow_largest_remainder() {
            let conn = fixture();
            for index in 1..=6 {
                add_mcq(
                    &conn,
                    &format!("phy:mechanics:00{index}"),
                    "phy:mechanics",
                    index,
                );
            }
            for index in 1..=2 {
                add_mcq(&conn, &format!("phy:optics:00{index}"), "phy:optics", index);
            }
            let mut request = request(4, &["phy:mechanics", "phy:optics"]);
            request.allocation = ChapterAllocation::Weighted(vec![
                ChapterWeight {
                    chapter_id: "phy:mechanics".into(),
                    weight: 75.0,
                },
                ChapterWeight {
                    chapter_id: "phy:optics".into(),
                    weight: 25.0,
                },
            ]);

            let plan = select(&conn, &request).unwrap();
            let mechanics = plan
                .chapters
                .iter()
                .find(|chapter| chapter.chapter_id == "phy:mechanics")
                .unwrap();
            let optics = plan
                .chapters
                .iter()
                .find(|chapter| chapter.chapter_id == "phy:optics")
                .unwrap();
            assert_eq!((mechanics.selected, optics.selected), (3, 1));
            assert_eq!((mechanics.available, optics.available), (6, 2));
        }

        #[test]
        fn manual_chapter_counts_are_exact_when_available() {
            let conn = fixture();
            for index in 1..=4 {
                add_mcq(
                    &conn,
                    &format!("phy:mechanics:00{index}"),
                    "phy:mechanics",
                    index,
                );
            }
            for index in 1..=4 {
                add_mcq(&conn, &format!("phy:optics:00{index}"), "phy:optics", index);
            }
            let mut request = request(4, &["phy:mechanics", "phy:optics"]);
            request.allocation = ChapterAllocation::Manual(vec![
                ChapterCount {
                    chapter_id: "phy:mechanics".into(),
                    count: 3,
                },
                ChapterCount {
                    chapter_id: "phy:optics".into(),
                    count: 1,
                },
            ]);

            let plan = select(&conn, &request).unwrap();
            let mechanics = plan
                .chapters
                .iter()
                .find(|chapter| chapter.chapter_id == "phy:mechanics")
                .unwrap();
            let optics = plan
                .chapters
                .iter()
                .find(|chapter| chapter.chapter_id == "phy:optics")
                .unwrap();
            assert_eq!((mechanics.selected, optics.selected), (3, 1));
        }

        #[test]
        fn exhausted_chapter_quota_redistributes() {
            let conn = fixture();
            add_mcq(&conn, "phy:mechanics:001", "phy:mechanics", 1);
            for index in 1..=5 {
                add_mcq(&conn, &format!("phy:optics:00{index}"), "phy:optics", index);
            }
            let mut request = request(4, &["phy:mechanics", "phy:optics"]);
            request.allocation = ChapterAllocation::Weighted(vec![
                ChapterWeight {
                    chapter_id: "phy:mechanics".into(),
                    weight: 50.0,
                },
                ChapterWeight {
                    chapter_id: "phy:optics".into(),
                    weight: 50.0,
                },
            ]);

            let plan = select(&conn, &request).unwrap();
            let mechanics = plan
                .chapters
                .iter()
                .find(|chapter| chapter.chapter_id == "phy:mechanics")
                .unwrap();
            let optics = plan
                .chapters
                .iter()
                .find(|chapter| chapter.chapter_id == "phy:optics")
                .unwrap();
            assert_eq!((mechanics.selected, optics.selected), (1, 3));
            assert!(plan.warnings.iter().any(|warning| matches!(
                warning,
                SelectionWarning::ChapterExhausted {
                    chapter_id,
                    ..
                } if chapter_id == "phy:mechanics"
            )));
        }

        #[test]
        fn reservations_only_block_the_same_mode() {
            let conn = single_question();
            add_mcq(&conn, "phy:mechanics:002", "phy:mechanics", 2);
            add_active_attempt(&conn, "attempt-1", "mini");
            reserve_questions(&conn, "attempt-1", &["phy:mechanics:001".to_string()]).unwrap();

            let mini = select(&conn, &request(2, &["phy:mechanics"])).unwrap();
            assert_eq!(selected_ids(&mini), vec!["phy:mechanics:002"]);

            let mut chapter = request(2, &["phy:mechanics"]);
            chapter.mode = Mode::Chapter;
            let chapter = select(&conn, &chapter).unwrap();
            assert_eq!(chapter.selected_count, 2);
        }

        #[test]
        fn selection_is_reproducible_for_a_seed() {
            let conn = fixture();
            for index in 1..=4 {
                add_mcq(
                    &conn,
                    &format!("phy:mechanics:00{index}"),
                    "phy:mechanics",
                    index,
                );
            }
            let request = request(2, &["phy:mechanics"]);
            let first = select(&conn, &request).unwrap();
            let second = select(&conn, &request).unwrap();
            assert_eq!(selected_ids(&first), selected_ids(&second));
        }

        #[test]
        fn rank_booster_uses_its_own_coverage_cycle() {
            let conn = single_question();
            add_mcq(&conn, "phy:mechanics:002", "phy:mechanics", 2);
            add_coverage(
                &conn,
                "rank_booster",
                "phy:mechanics:001",
                3,
                2,
                "2026-01-01 10:00:00",
            );

            let mut request = request(1, &["phy:mechanics"]);
            request.mode = Mode::RankBooster;
            let plan = select(&conn, &request).unwrap();
            assert_eq!(plan.min_cycle, 0);
            assert_eq!(selected_ids(&plan), vec!["phy:mechanics:002"]);
        }

        #[test]
        fn revision_mode_is_rejected() {
            let conn = single_question();
            let mut request = request(1, &["phy:mechanics"]);
            request.mode = Mode::Revision;
            assert!(select(&conn, &request).is_err());
        }
    }
}
