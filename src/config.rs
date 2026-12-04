use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::PathBuf,
};

/// Slot entry standing for "every app that no slot claims".
pub const REMAINING: &str = "*";

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Config {
    pub slots: HashMap<char, Vec<String>>, // keys 0..=5 and a,s,d,f -> bundle ids, plus REMAINING
}

impl Config {
    fn path() -> PathBuf {
        let mut p = dirs::config_dir().unwrap();
        p.push("macslot");
        fs::create_dir_all(&p).ok();
        p.push("config.json");
        p
    }

    pub fn load() -> Self {
        fs::read_to_string(Self::path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(Self::example)
    }

    pub fn save(&self) {
        fs::write(Self::path(), serde_json::to_string_pretty(self).unwrap()).ok();
    }

    pub fn configured(&self) -> HashSet<&str> {
        self.slots.values().flatten().map(String::as_str).collect()
    }

    pub fn wants_remaining(&self, slot: char) -> bool {
        self.slots
            .get(&slot)
            .is_some_and(|ids| ids.iter().any(|id| id == REMAINING))
    }

    /// Add the app to the slot, or remove it if it is already there.
    pub fn toggle(&mut self, slot: char, bundle_id: &str) {
        let apps = self.slots.entry(slot).or_default();
        match apps.iter().position(|a| a == bundle_id) {
            Some(i) => {
                apps.remove(i);
            }
            None => apps.push(bundle_id.to_string()),
        }
        if apps.is_empty() {
            self.slots.remove(&slot);
        }
    }

    fn example() -> Self {
        let mut slots = HashMap::new();
        slots.insert(
            '8',
            vec!["com.google.Chrome".into(), "com.apple.Safari".into()],
        );
        slots.insert(
            '9',
            vec!["com.apple.Terminal".into(), "com.googlecode.iterm2".into()],
        );
        Self { slots }
    }
}

#[cfg(test)]
mod tests {
    use super::Config;

    #[test]
    fn remaining_is_a_slot_entry_like_any_other() {
        use super::REMAINING;
        let mut cfg = Config::default();
        cfg.toggle('4', REMAINING);
        assert!(cfg.wants_remaining('4'));
        assert_eq!(cfg.slots[&'4'], [REMAINING]);
        cfg.toggle('4', REMAINING);
        assert!(!cfg.wants_remaining('4'));
        assert!(!cfg.slots.contains_key(&'4'));
    }

    #[test]
    fn toggle_adds_then_removes_and_drops_empty_slots() {
        let mut cfg = Config::default();
        cfg.toggle('3', "com.a");
        cfg.toggle('3', "com.b");
        assert_eq!(cfg.slots[&'3'], ["com.a", "com.b"]);

        cfg.toggle('3', "com.a");
        assert_eq!(cfg.slots[&'3'], ["com.b"]);

        cfg.toggle('3', "com.b");
        assert!(!cfg.slots.contains_key(&'3'));
    }
}
