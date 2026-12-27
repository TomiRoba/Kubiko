//! Player preferences and record, stored as `key=value` lines.

use crate::audio::TRACKS;
use crate::draw::THEMES;
use crate::game::{Game, MAX, N};
use crate::i18n::{self, LANGS};

pub struct Settings {
    pub lang: usize,
    pub theme: usize,
    /// The tune heard last; the next start moves on from it.
    pub track: usize,
    pub music: f32,
    pub sounds: f32,
    pub vibration: bool,
    /// Look for a new version at start.
    pub updates: bool,
}

/// What is kept of one board: the classic or the large one.
#[derive(Default)]
pub struct Kept {
    pub best: u32,
    pub game: Option<Game>,
    /// Earlier positions of that game, oldest first.
    pub past: Vec<Game>,
}

/// Earlier positions that survive a restart; while playing there is no limit.
const PAST: usize = 100;
const SIZES: [usize; 2] = [N, MAX];
const KEYS: [[&str; 3]; 2] = [["best", "game", "past"], ["best10", "game10", "past10"]];

pub struct Save {
    pub settings: Settings,
    /// The classic board, then the large one.
    pub kept: [Kept; 2],
    /// The large board was played last.
    pub large: bool,
    /// Blocks of the town.
    pub bricks: u32,
    /// The version that wrote the save; empty before 0.9.0.
    pub seen: String,
}

/// Anything missing or broken falls back to its default.
/// The language follows the system until the player changes it.
pub fn parse(text: &str, locale: &str) -> Save {
    let mut save = Save {
        settings: Settings {
            lang: i18n::from_locale(locale),
            theme: 0,
            track: TRACKS - 1,
            music: 0.4,
            sounds: 0.6,
            vibration: true,
            updates: true,
        },
        kept: Default::default(),
        large: false,
        bricks: 0,
        seen: String::new(),
    };
    let s = &mut save.settings;
    let volume = |v: &str, old: f32| v.parse::<f32>().map_or(old, |v| v.clamp(0.0, 1.0));
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else { continue };
        match k {
            "lang" => s.lang = LANGS.iter().position(|l| l.code == v).unwrap_or(s.lang),
            "theme" => s.theme = v.parse().ok().filter(|&i| i < THEMES.len()).unwrap_or(0),
            "track" => s.track = v.parse().ok().filter(|&i| i < TRACKS).unwrap_or(s.track),
            "music" => s.music = volume(v, s.music),
            "sounds" => s.sounds = volume(v, s.sounds),
            "vibration" => s.vibration = v != "0",
            "updates" => s.updates = v != "0",
            "seen" => save.seen = v.into(),
            "large" => save.large = v == "1",
            "bricks" => save.bricks = v.parse().unwrap_or(0),
            _ => {
                for ((kept, keys), size) in save.kept.iter_mut().zip(KEYS).zip(SIZES) {
                    match keys.iter().position(|&key| key == k) {
                        Some(0) => kept.best = v.parse().unwrap_or(0),
                        Some(1) => kept.game = Game::deserialize(v).filter(|g| g.size == size),
                        Some(_) => kept.past = v.split('|').filter_map(Game::read).filter(|g| g.size == size).collect(),
                        None => {}
                    }
                }
            }
        }
    }
    save
}

/// A round as it is saved: the record, the game if one is going on, its past.
pub type Round<'a> = (u32, Option<&'a Game>, &'a [Game]);

pub fn serialize(s: &Settings, rounds: [Round; 2], large: bool, bricks: u32) -> String {
    let mut out = format!(
        "lang={}\ntheme={}\ntrack={}\nmusic={}\nsounds={}\nvibration={}\nupdates={}\nseen={}\nlarge={}\nbricks={bricks}\n",
        LANGS[s.lang].code, s.theme, s.track, s.music, s.sounds, s.vibration as u8,
        s.updates as u8, crate::update::VERSION, large as u8,
    );
    for ([best_key, game_key, past_key], (best, game, past)) in KEYS.into_iter().zip(rounds) {
        out += &format!("{best_key}={best}\n");
        let Some(game) = game else { continue };
        out += &format!("{game_key}={}\n", game.serialize());
        let past: Vec<String> = past[past.len().saturating_sub(PAST)..].iter().map(Game::serialize).collect();
        if !past.is_empty() {
            out += &format!("{past_key}={}\n", past.join("|"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_setting_survives_a_restart() {
        let s = Settings { lang: 4, theme: 3, track: 2, music: 0.0, sounds: 0.25, vibration: false, updates: false };
        let (small, large) = (Game::new(N, 3), Game::new(MAX, 4));
        let mut moved = large.clone();
        let (x, y) = moved.cells().find(|&(x, y)| moved.can_place(moved.tray[0].unwrap(), x, y)).unwrap();
        moved.place(0, x, y).unwrap();
        let past = vec![large.clone(); 300];
        let rounds = [(77, Some(&small), &[][..]), (88, Some(&moved), &past[..])];
        let back = parse(&serialize(&s, rounds, true, 1234), "ru-RU");
        assert_eq!((back.large, back.bricks), (true, 1234));
        assert_eq!((back.kept[0].best, back.kept[1].best), (77, 88));
        assert_eq!(back.kept[0].game.as_ref().unwrap().tray, small.tray);
        assert_eq!(back.kept[1].game.as_ref().unwrap().board, moved.board);
        assert_eq!((back.kept[0].past.len(), back.kept[1].past.len()), (0, PAST));
        assert_eq!(back.kept[1].past[0].tray, large.tray);
        assert_eq!(back.settings.lang, 4);
        assert_eq!(back.settings.theme, 3);
        assert_eq!(back.settings.track, 2);
        assert_eq!(back.settings.music, 0.0);
        assert_eq!(back.settings.sounds, 0.25);
        assert!(!back.settings.vibration);
        assert!(!back.settings.updates);
        assert_eq!(back.seen, crate::update::VERSION);
    }

    #[test]
    fn first_start_follows_the_system_language() {
        assert_eq!(LANGS[parse("", "ru_RU").settings.lang].code, "ru");
        assert_eq!(LANGS[parse("", "de-DE").settings.lang].code, "de");
        assert_eq!(LANGS[parse("", "ja-JP").settings.lang].code, "ru");
    }
}
