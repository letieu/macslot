use crate::{
    config::{Config, REMAINING},
    macos::{
        apps,
        windows::{self, WinInfo},
    },
};

pub enum Outcome {
    Nothing,
    Focused,
    Pick(Vec<WinInfo>),
}

pub fn trigger(slot: char, cfg: &Config) -> Outcome {
    let running = apps::running_apps();
    let ids = cfg.slots.get(&slot).cloned().unwrap_or_default();

    let mut wins: Vec<WinInfo> = running
        .iter()
        .filter(|a| ids.contains(&a.bundle_id))
        .flat_map(windows::window_of)
        .collect();

    // a slot can also cover the leftovers: every window no slot claims
    if cfg.wants_remaining(slot) {
        let configured = cfg.configured();
        wins.extend(
            running
                .iter()
                .filter(|a| !configured.contains(a.bundle_id.as_str()))
                .flat_map(windows::window_of),
        );
    }

    if wins.is_empty() {
        if let Some(id) = ids.iter().find(|id| *id != REMAINING) {
            apps::launch(id);
        }
        return Outcome::Nothing;
    }

    match wins.len() {
        1 => {
            windows::focus(&wins[0]);
            Outcome::Focused
        }
        _ => Outcome::Pick(wins),
    }
}
