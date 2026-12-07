use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameworkChapter {
    pub slug: &'static str,
    pub name: &'static str,
    pub weight: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubjectFramework {
    pub subject_id: &'static str,
    pub name: &'static str,
    pub chapters: &'static [FrameworkChapter],
}

macro_rules! chapters {
    ($(($slug:literal, $name:literal)),+ $(,)?) => {
        &[$(FrameworkChapter { slug: $slug, name: $name, weight: 0.0 }),+]
    };
}

const MATHS_CHAPTERS: &[FrameworkChapter] = chapters![
    ("sets-relations", "Sets, Relations & Functions"),
    ("quadratic", "Quadratic Equations"),
    ("sequences", "Sequences & Series"),
    ("binomial", "Binomial Theorem"),
    ("permutations", "Permutations & Combinations"),
    ("complex", "Complex Numbers"),
    ("matrices", "Matrices"),
    ("determinants", "Determinants"),
    ("straight-lines", "Straight Lines"),
    ("circles", "Circles"),
    ("conic-sections", "Conic Sections"),
    ("three-dimensional", "Three-Dimensional Geometry"),
    ("vectors", "Vector Algebra"),
    ("statistics", "Statistics"),
    ("probability", "Probability"),
    ("trigonometry", "Trigonometric Ratios & Equations"),
    ("inverse-trigonometry", "Inverse Trigonometric Functions"),
    (
        "limits-continuity",
        "Limits, Continuity & Differentiability"
    ),
    ("differentiation", "Differentiation"),
    ("applications-derivatives", "Applications of Derivatives"),
    ("integration", "Indefinite Integration"),
    ("definite-integrals", "Definite Integrals & Areas"),
    ("differential-equations", "Differential Equations"),
];

const CHEM_CHAPTERS: &[FrameworkChapter] = chapters![
    ("mole", "Some Basic Concepts of Chemistry"),
    ("atomic-structure", "Atomic Structure"),
    ("chemical-bonding", "Chemical Bonding"),
    ("states", "States of Matter"),
    ("thermodynamics", "Thermodynamics"),
    ("equilibrium", "Equilibrium"),
    ("redox", "Redox Reactions"),
    ("electrochemistry", "Electrochemistry"),
    ("kinetics", "Chemical Kinetics"),
    ("solutions", "Solutions"),
    ("surface-chemistry", "Surface Chemistry"),
    ("metallurgy", "General Principles of Metallurgy"),
    ("p-block", "p-Block Elements"),
    ("d-block", "d- and f-Block Elements"),
    ("coordination", "Coordination Compounds"),
    ("haloalkanes", "Haloalkanes & Haloarenes"),
    ("alcohols", "Alcohols, Phenols & Ethers"),
    ("aldehydes", "Aldehydes, Ketones & Carboxylic Acids"),
    ("amines", "Amines"),
    ("biomolecules", "Biomolecules"),
    ("polymers", "Polymers"),
    ("everyday", "Chemistry in Everyday Life"),
    ("practical", "Practical Chemistry"),
];

pub const MATHEMATICS: SubjectFramework = SubjectFramework {
    subject_id: "math",
    name: "Mathematics",
    chapters: MATHS_CHAPTERS,
};

pub const CHEMISTRY: SubjectFramework = SubjectFramework {
    subject_id: "chem",
    name: "Chemistry",
    chapters: CHEM_CHAPTERS,
};

/// Placeholder blueprints use equal weights until real paper analysis exists.
pub fn framework_weights(framework: &SubjectFramework) -> Vec<(String, f64)> {
    let weight = 100.0 / framework.chapters.len() as f64;
    framework
        .chapters
        .iter()
        .map(|chapter| (format!("{}:{}", framework.subject_id, chapter.slug), weight))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn framework_taxonomies_have_unique_chapters_and_weights_sum_to_100() {
        for framework in [MATHEMATICS, CHEMISTRY] {
            let weights = framework_weights(&framework);
            assert_eq!(weights.len(), framework.chapters.len());
            let total: f64 = weights.iter().map(|(_, weight)| weight).sum();
            assert!((total - 100.0).abs() < 1e-9);
            let unique: std::collections::HashSet<_> = framework
                .chapters
                .iter()
                .map(|chapter| chapter.slug)
                .collect();
            assert_eq!(unique.len(), framework.chapters.len());
        }
    }
}
