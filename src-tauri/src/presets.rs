use crate::models::{EqCategory, EqPreset};

pub fn builtin_presets() -> Vec<EqPreset> {
    vec![
        // FPS
        EqPreset {
            id: "fps_footsteps".into(),
            name: "FPS Footsteps".into(),
            category: EqCategory::Fps,
            gains: vec![-4.0, -4.0, -3.0, -1.0, 0.0, 2.0, 4.0, 5.0, 3.0, 1.0],
            is_built_in: true,
        },
        EqPreset {
            id: "fps_cs2_val".into(),
            name: "CS2 / Valorant".into(),
            category: EqCategory::Fps,
            gains: vec![-4.5, -3.5, -2.0, -0.5, 0.5, 2.0, 4.5, 5.5, 3.5, 1.5],
            is_built_in: true,
        },
        EqPreset {
            id: "fps_br_warzone".into(),
            name: "Battle Royale / Warzone".into(),
            category: EqCategory::Fps,
            gains: vec![-3.0, -3.0, -2.0, -1.0, 0.5, 2.5, 4.0, 4.5, 2.5, 1.0],
            is_built_in: true,
        },
        EqPreset {
            id: "fps_r6_vincent".into(),
            name: "Tactical / R6 Siege (Vincent)".into(),
            category: EqCategory::Fps,
            gains: vec![0.0, -3.0, -3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            is_built_in: true,
        },
        // Games
        EqPreset {
            id: "game_rpg".into(),
            name: "RPG / Story".into(),
            category: EqCategory::Games,
            gains: vec![3.0, 2.5, 1.5, 0.5, 0.0, 1.0, 2.0, 2.0, 1.5, 1.0],
            is_built_in: true,
        },
        EqPreset {
            id: "game_racing".into(),
            name: "Racing / Sim".into(),
            category: EqCategory::Games,
            gains: vec![4.0, 3.5, 2.5, 1.0, 0.5, 1.5, 2.0, 1.5, 1.0, 0.5],
            is_built_in: true,
        },
        EqPreset {
            id: "game_action".into(),
            name: "Action / Immersion".into(),
            category: EqCategory::Games,
            gains: vec![4.5, 3.5, 2.0, 0.0, -0.5, 1.0, 2.5, 3.0, 2.0, 1.0],
            is_built_in: true,
        },
        // Movies & Voice
        EqPreset {
            id: "movie_cinema".into(),
            name: "Cinema / Movies".into(),
            category: EqCategory::MoviesVoice,
            gains: vec![4.5, 4.0, 2.5, 0.5, 0.0, 1.5, 2.5, 2.0, 1.5, 1.0],
            is_built_in: true,
        },
        EqPreset {
            id: "movie_dialogue".into(),
            name: "Dialogue / Podcast".into(),
            category: EqCategory::MoviesVoice,
            gains: vec![-3.0, -2.0, -1.0, 0.5, 2.5, 3.5, 3.5, 2.0, 0.0, -1.0],
            is_built_in: true,
        },
        // Music
        EqPreset {
            id: "music_flat".into(),
            name: "Flat (Neutral)".into(),
            category: EqCategory::Music,
            gains: vec![0.0; 10],
            is_built_in: true,
        },
        EqPreset {
            id: "music_bass".into(),
            name: "Bass Boost".into(),
            category: EqCategory::Music,
            gains: vec![6.0, 5.0, 4.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            is_built_in: true,
        },
        EqPreset {
            id: "music_vshape".into(),
            name: "V-Shape".into(),
            category: EqCategory::Music,
            gains: vec![5.0, 4.0, 2.0, 0.0, -2.0, -2.0, 0.0, 2.0, 4.0, 5.0],
            is_built_in: true,
        },
        EqPreset {
            id: "music_rock".into(),
            name: "Rock / Metal".into(),
            category: EqCategory::Music,
            gains: vec![3.5, 2.5, 1.0, -1.0, -1.5, 1.0, 3.0, 4.0, 3.0, 2.0],
            is_built_in: true,
        },
        EqPreset {
            id: "music_pop".into(),
            name: "Pop".into(),
            category: EqCategory::Music,
            gains: vec![-1.0, 1.5, 3.0, 2.0, 0.0, 1.0, 2.5, 3.0, 2.0, 1.0],
            is_built_in: true,
        },
        EqPreset {
            id: "music_edm".into(),
            name: "Electronic / EDM".into(),
            category: EqCategory::Music,
            gains: vec![5.5, 4.5, 2.5, 0.0, -1.5, 0.5, 2.0, 3.5, 4.0, 3.0],
            is_built_in: true,
        },
        EqPreset {
            id: "music_acoustic".into(),
            name: "Acoustic / Vocals".into(),
            category: EqCategory::Music,
            gains: vec![-1.5, -0.5, 0.5, 1.5, 2.5, 3.0, 2.5, 1.5, 1.0, 0.5],
            is_built_in: true,
        },
        EqPreset {
            id: "music_treble".into(),
            name: "Treble Boost".into(),
            category: EqCategory::Music,
            gains: vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 4.0, 5.0, 6.0],
            is_built_in: true,
        },
        // HyperX Classics
        EqPreset {
            id: "hyperx_janice".into(),
            name: "Janice (NGENUITY 3)".into(),
            category: EqCategory::Hyperx,
            gains: vec![3.2, 1.9, 0.7, 0.5, 0.9, 3.7, 5.5, 3.0, 0.0, 0.0],
            is_built_in: true,
        },
    ]
}

pub fn find_builtin(id: &str) -> Option<EqPreset> {
    builtin_presets().into_iter().find(|p| p.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::EQ_OFFICIAL_RANGE_DB;
    use std::collections::HashSet;

    #[test]
    fn has_exact_18_valid_builtin_presets() {
        let all = builtin_presets();
        assert_eq!(all.len(), 18);
        let ids: HashSet<_> = all.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids.len(), 18);
        for p in &all {
            assert_eq!(p.gains.len(), 10, "preset {} must have 10 bands", p.id);
            assert!(p.is_built_in);
            for &g in &p.gains {
                assert!(
                    (-EQ_OFFICIAL_RANGE_DB..=EQ_OFFICIAL_RANGE_DB).contains(&g),
                    "preset {} gain {} out of ±8 dB",
                    p.id,
                    g
                );
            }
        }
        assert_eq!(
            find_builtin("fps_r6_vincent").unwrap().gains,
            vec![0.0, -3.0, -3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
        );
        assert_eq!(
            find_builtin("hyperx_janice").unwrap().gains,
            vec![3.2, 1.9, 0.7, 0.5, 0.9, 3.7, 5.5, 3.0, 0.0, 0.0]
        );
    }
}
