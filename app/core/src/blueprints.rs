use crate::error::{CoreError, Result};
use crate::selection::ChapterWeight;

/// Initial JEE Physics chapter weights, averaged from 2019–2026 papers.
///
/// Experimental Skills is a first-class 3.0% allocation. Weights sum to 100%.
pub const JEE_PHYSICS_WEIGHTS: &[(&str, f64)] = &[
    ("modern-physics", 8.0),
    ("ray-optics", 6.0),
    ("current", 5.8),
    ("electrostatics", 5.6),
    ("magnetism", 5.6),
    ("rotational-motion", 5.0),
    ("units", 4.4),
    ("ktg", 4.3),
    ("emi", 4.3),
    ("capacitors", 4.1),
    ("kinematics", 4.1),
    ("semiconductors", 3.8),
    ("wave-optics", 3.7),
    ("fluids", 3.7),
    ("work-power-energy", 3.3),
    ("gravitation", 3.3),
    ("shm", 3.3),
    ("waves", 3.1),
    ("laws-of-motion", 2.7),
    ("com-collision", 2.7),
    ("ac", 2.7),
    ("em-waves", 2.7),
    ("thermal", 2.6),
    ("solids", 2.2),
    ("experimental-skills", 3.0),
];

/// Chapter IDs in the imported pack are namespaced (`phy:<slug>`).
pub fn jee_physics_weights() -> Vec<ChapterWeight> {
    JEE_PHYSICS_WEIGHTS
        .iter()
        .map(|(slug, weight)| ChapterWeight {
            chapter_id: format!("phy:{slug}"),
            weight: *weight,
        })
        .collect()
}

/// Equal weights for an arbitrary chapter selection, normalised to 100.
pub fn equal_weights(chapter_ids: &[String]) -> Vec<ChapterWeight> {
    if chapter_ids.is_empty() {
        return Vec::new();
    }
    let weight = 100.0 / chapter_ids.len() as f64;
    chapter_ids
        .iter()
        .map(|chapter_id| ChapterWeight {
            chapter_id: chapter_id.clone(),
            weight,
        })
        .collect()
}

/// Validate custom/JEE weights before a builder preview.
pub fn validate_weights(weights: &[ChapterWeight]) -> Result<()> {
    if weights.is_empty() {
        return Err(CoreError::InvalidData(
            "at least one chapter weight is required".into(),
        ));
    }
    let mut seen = std::collections::HashSet::new();
    let mut total = 0.0;
    for weight in weights {
        if !weight.weight.is_finite() || weight.weight < 0.0 {
            return Err(CoreError::InvalidData(format!(
                "invalid weight for {}: {}",
                weight.chapter_id, weight.weight
            )));
        }
        if !seen.insert(weight.chapter_id.as_str()) {
            return Err(CoreError::InvalidData(format!(
                "duplicate chapter weight: {}",
                weight.chapter_id
            )));
        }
        total += weight.weight;
    }
    if (total - 100.0).abs() > 0.001 {
        return Err(CoreError::InvalidData(format!(
            "chapter weights must sum to 100, got {total:.3}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jee_physics_weights_sum_to_one_hundred() {
        let weights = jee_physics_weights();
        let total: f64 = weights.iter().map(|weight| weight.weight).sum();
        assert!((total - 100.0).abs() < 1e-9, "weights sum to {total}");
        assert_eq!(weights.len(), 25);
        validate_weights(&weights).unwrap();
        assert!(weights.iter().any(|weight| {
            weight.chapter_id == "phy:experimental-skills" && (weight.weight - 3.0).abs() < 1e-9
        }));
    }

    #[test]
    fn equal_weights_are_normalised() {
        let weights = equal_weights(&[
            "phy:mechanics".to_string(),
            "phy:optics".to_string(),
            "phy:modern-physics".to_string(),
        ]);
        validate_weights(&weights).unwrap();
        assert!((weights[0].weight - 100.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn invalid_weights_are_rejected() {
        assert!(validate_weights(&[]).is_err());
        assert!(
            validate_weights(&[ChapterWeight {
                chapter_id: "phy:mechanics".into(),
                weight: 90.0,
            }])
            .is_err()
        );
        assert!(
            validate_weights(&[ChapterWeight {
                chapter_id: "phy:mechanics".into(),
                weight: -1.0,
            }])
            .is_err()
        );
    }
}
