use std::collections::HashMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AchievementId {
    FirstChord,
    MinorFeel,
    Accidentals,
    ComboFive,
    RankS,
    FirstChapter,
    LoopMaster,
    NeuralCalibrator,
}

impl AchievementId {
    pub const ALL: [AchievementId; 8] = [
        Self::FirstChord,
        Self::MinorFeel,
        Self::Accidentals,
        Self::ComboFive,
        Self::RankS,
        Self::FirstChapter,
        Self::LoopMaster,
        Self::NeuralCalibrator,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::FirstChord => "Primeiro Acorde",
            Self::MinorFeel => "Lado Sombrio",
            Self::Accidentals => "Mestre dos Acidentes",
            Self::ComboFive => "Em Fluxo (Combo x5)",
            Self::RankS => "Perfeicao Rank S",
            Self::FirstChapter => "Graduado Cap. 1",
            Self::LoopMaster => "Loop Master",
            Self::NeuralCalibrator => "Calibrador Neural",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::FirstChord => "Acertou o primeiro acorde na Academia.",
            Self::MinorFeel => "Tocou um acorde Menor girando a mao para baixo.",
            Self::Accidentals => "Tocou um Sustenido (#) ou Bemol (b).",
            Self::ComboFive => "Fez 5 acertos seguidos sem errar.",
            Self::RankS => "Fechou uma licao ou musica com Rank S.",
            Self::FirstChapter => "Concluiu todas as licoes do Capitulo 1.",
            Self::LoopMaster => "Gravou e fechou uma base no Loop Session.",
            Self::NeuralCalibrator => "Treinou a rede neural com a propria mao.",
        }
    }

    pub fn xp_reward(self) -> u32 {
        match self {
            Self::FirstChord => 50,
            Self::MinorFeel => 75,
            Self::Accidentals => 100,
            Self::ComboFive => 100,
            Self::RankS => 200,
            Self::FirstChapter => 180,
            Self::LoopMaster => 120,
            Self::NeuralCalibrator => 120,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SongRecord {
    pub best_score: u32,
    pub best_accuracy: u32,
    pub best_rank: String, // "S" | "A" | "B" | "C"
    pub best_stars: u8,    // 1..3
    pub completions: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaderboardEntry {
    pub player_name: String,
    pub lesson_id: String,
    pub lesson_title: String,
    pub score: u32,
    pub accuracy: u32,
    pub rank: String,
    pub stars: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerProfile {
    pub player_name: String,
    pub xp: u32,
    pub total_chords_hit: u32,
    pub best_streak: u32,
    pub lessons_completed: Vec<String>,
    pub achievements: Vec<AchievementId>,
    pub records: HashMap<String, SongRecord>,
    pub leaderboard: Vec<LeaderboardEntry>,
    #[serde(default)]
    pub camera_index: usize,
}

impl Default for PlayerProfile {
    fn default() -> Self {
        Self {
            player_name: "Maestro".to_string(),
            xp: 0,
            total_chords_hit: 0,
            best_streak: 0,
            lessons_completed: Vec::new(),
            achievements: Vec::new(),
            records: HashMap::new(),
            leaderboard: Vec::new(),
            camera_index: 0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LessonCompletion<'a> {
    pub lesson_id: &'a str,
    pub lesson_title: &'a str,
    pub score: u32,
    pub accuracy: u32,
    pub max_streak: u32,
    pub chords_hit: u32,
    pub hit_minor: bool,
    pub hit_accidental: bool,
}

#[derive(Debug, Clone)]
pub struct LessonRewardSummary {
    pub lesson_id: String,
    pub lesson_title: String,
    pub score: u32,
    pub accuracy: u32,
    pub max_streak: u32,
    pub rank: String,
    pub stars: u8,
    pub xp_gained: u32,
    pub leveled_up: bool,
    pub new_level: u32,
    pub new_achievements: Vec<AchievementId>,
    pub mozzi_comment: String,
}

impl PlayerProfile {
    pub fn level(&self) -> u32 {
        // Smooth RPG curve: Lv 1 = 0 XP, Lv 2 = 250, Lv 3 = 600, Lv 4 = 1050...
        let mut lvl = 1u32;
        let mut needed = 250u32;
        let mut rem = self.xp;
        while rem >= needed {
            rem -= needed;
            lvl += 1;
            needed += 100;
        }
        lvl
    }

    pub fn level_progress(&self) -> (u32, u32, f32) {
        let mut needed = 250u32;
        let mut rem = self.xp;
        while rem >= needed {
            rem -= needed;
            needed += 100;
        }
        (rem, needed, (rem as f32 / needed.max(1) as f32).clamp(0.0, 1.0))
    }

    pub fn rank_title(&self) -> &'static str {
        match self.level() {
            1..=2 => "Iniciante",
            3..=4 => "Aprendiz Harmonico",
            5..=7 => "Sintetizador",
            8..=11 => "Virtuoso",
            _ => "Maestro Aether",
        }
    }

    pub fn unlock_achievement(&mut self, id: AchievementId) -> bool {
        if !self.achievements.contains(&id) {
            self.achievements.push(id);
            self.xp = self.xp.saturating_add(id.xp_reward());
            return true;
        }
        false
    }

    pub fn has_completed(&self, lesson_id: &str) -> bool {
        self.lessons_completed.iter().any(|s| s == lesson_id)
    }

    pub fn record_lesson_completion(
        &mut self,
        completion: LessonCompletion<'_>,
    ) -> LessonRewardSummary {
        let LessonCompletion {
            lesson_id,
            lesson_title,
            score,
            accuracy,
            max_streak,
            chords_hit,
            hit_minor,
            hit_accidental,
        } = completion;
        let prev_level = self.level();
        self.total_chords_hit = self.total_chords_hit.saturating_add(chords_hit);
        self.best_streak = self.best_streak.max(max_streak);

        let (rank, stars) = compute_rank_and_stars(accuracy, score);
        let first_clear = !self.has_completed(lesson_id);
        if first_clear {
            self.lessons_completed.push(lesson_id.to_string());
        }

        let base_xp = 90 + (accuracy * 2) / 3 + (stars as u32 * 35) + if first_clear { 80 } else { 0 };
        self.xp = self.xp.saturating_add(base_xp);

        // Check achievements
        let mut new_achs = Vec::new();
        if chords_hit > 0 && self.unlock_achievement(AchievementId::FirstChord) {
            new_achs.push(AchievementId::FirstChord);
        }
        if hit_minor && self.unlock_achievement(AchievementId::MinorFeel) {
            new_achs.push(AchievementId::MinorFeel);
        }
        if hit_accidental && self.unlock_achievement(AchievementId::Accidentals) {
            new_achs.push(AchievementId::Accidentals);
        }
        if max_streak >= 5 && self.unlock_achievement(AchievementId::ComboFive) {
            new_achs.push(AchievementId::ComboFive);
        }
        if rank == "S" && self.unlock_achievement(AchievementId::RankS) {
            new_achs.push(AchievementId::RankS);
        }
        if self.has_completed("ch1_l1")
            && self.has_completed("ch1_l2")
            && self.has_completed("ch1_l3")
            && self.unlock_achievement(AchievementId::FirstChapter)
        {
            new_achs.push(AchievementId::FirstChapter);
        }

        let ach_xp: u32 = new_achs.iter().map(|a| a.xp_reward()).sum();
        let total_xp_gained = base_xp + ach_xp;

        // Update personal best
        let entry = self
            .records
            .entry(lesson_id.to_string())
            .or_insert_with(|| SongRecord {
                best_score: 0,
                best_accuracy: 0,
                best_rank: "C".to_string(),
                best_stars: 0,
                completions: 0,
            });
        entry.completions += 1;
        if score >= entry.best_score {
            entry.best_score = score;
        }
        if accuracy >= entry.best_accuracy {
            entry.best_accuracy = accuracy;
        }
        if stars >= entry.best_stars {
            entry.best_stars = stars;
            entry.best_rank = rank.clone();
        }

        // Append to local leaderboard & keep top 50 sorted by score
        self.leaderboard.push(LeaderboardEntry {
            player_name: self.player_name.clone(),
            lesson_id: lesson_id.to_string(),
            lesson_title: lesson_title.to_string(),
            score,
            accuracy,
            rank: rank.clone(),
            stars,
        });
        self.leaderboard.sort_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then_with(|| b.accuracy.cmp(&a.accuracy))
        });
        if self.leaderboard.len() > 50 {
            self.leaderboard.truncate(50);
        }

        let new_level = self.level();
        let mozzi_comment = match rank.as_str() {
            "S" => "Execucao limpa do comeco ao fim. Rank S merecido.".to_string(),
            "A" => "Otimo controle nos acordes. Mais um pouco de precisao e sai o Rank S.".to_string(),
            "B" => "Pegou bem a sequencia. Mais uma passada para firmar as trocas.".to_string(),
            _ => "Bom aquecimento. Faca mais uma rodada com calma para subir a precisao.".to_string(),
        };

        LessonRewardSummary {
            lesson_id: lesson_id.to_string(),
            lesson_title: lesson_title.to_string(),
            score,
            accuracy,
            max_streak,
            rank,
            stars,
            xp_gained: total_xp_gained,
            leveled_up: new_level > prev_level,
            new_level,
            new_achievements: new_achs,
            mozzi_comment,
        }
    }
}

pub fn compute_rank_and_stars(accuracy: u32, score: u32) -> (String, u8) {
    if accuracy >= 95 && score >= 450 {
        ("S".to_string(), 3)
    } else if accuracy >= 84 {
        ("A".to_string(), 3)
    } else if accuracy >= 70 {
        ("B".to_string(), 2)
    } else {
        ("C".to_string(), 1)
    }
}

/// Cross-platform profile storage (Steam Cloud ready path convention)
pub struct ProfileStore {
    path: PathBuf,
    pub profile: PlayerProfile,
}

impl ProfileStore {
    pub fn default_path() -> PathBuf {
        #[cfg(target_os = "windows")]
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);

        #[cfg(target_os = "macos")]
        let base = std::env::var_os("HOME")
            .map(|h| PathBuf::from(h).join("Library/Application Support"))
            .unwrap_or_else(std::env::temp_dir);

        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        let base = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share"))
            })
            .unwrap_or_else(std::env::temp_dir);

        base.join("AetherSynth").join("profile.json")
    }

    pub fn load_default() -> Self {
        Self::load_from(Self::default_path())
    }

    pub fn load_from(path: PathBuf) -> Self {
        let profile = std::fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str::<PlayerProfile>(&raw).ok())
            .unwrap_or_default();
        Self { path, profile }
    }

    pub fn save(&self) {
        if let Some(parent) = self.path.parent() {
            if let Err(e) = std::fs::create_dir_all(parent) {
                eprintln!("Falha ao criar diretorio do perfil {:?}: {}", parent, e);
                return;
            }
        }
        match serde_json::to_string_pretty(&self.profile) {
            Ok(json) => {
                if let Err(e) = std::fs::write(&self.path, json) {
                    eprintln!("Falha ao salvar perfil {:?}: {}", self.path, e);
                }
            }
            Err(e) => eprintln!("Falha ao serializar perfil: {}", e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_awards_xp_rank_achievements_and_persists() {
        let tmp = std::env::temp_dir().join("aethersynth_profile_test.json");
        let _ = std::fs::remove_file(&tmp);

        let mut store = ProfileStore::load_from(tmp.clone());
        assert_eq!(store.profile.level(), 1);

        let rew = store.profile.record_lesson_completion(LessonCompletion {
            lesson_id: "ch1_l1",
            lesson_title: "Primeiros 3 Acordes",
            score: 850,
            accuracy: 96,
            max_streak: 6,
            chords_hit: 6,
            hit_minor: true,
            hit_accidental: false,
        });
        assert_eq!(rew.rank, "S");
        assert_eq!(rew.stars, 3);
        assert!(rew.new_achievements.contains(&AchievementId::FirstChord));
        assert!(rew.new_achievements.contains(&AchievementId::MinorFeel));
        assert!(rew.new_achievements.contains(&AchievementId::ComboFive));
        assert!(rew.new_achievements.contains(&AchievementId::RankS));
        assert!(store.profile.level() >= 2);
        assert_eq!(store.profile.leaderboard.len(), 1);

        store.save();
        let reloaded = ProfileStore::load_from(tmp.clone());
        assert_eq!(reloaded.profile.xp, store.profile.xp);
        assert_eq!(reloaded.profile.leaderboard.len(), 1);
        let _ = std::fs::remove_file(&tmp);
    }
}
