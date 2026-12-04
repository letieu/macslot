use crate::macos::windows::WinInfo;

pub struct PickerState {
    pub wins: Vec<WinInfo>,
    pub selected: usize,
    pub slot: char,
}

impl PickerState {
    pub fn new(slot: char, wins: Vec<WinInfo>, advance: bool) -> Self {
        Self {
            wins,
            slot,
            selected: if advance { 1 } else { 0 },
        }
    }

    pub fn next(&mut self) {
        self.selected = (self.selected + 1) % (self.wins.len());
    }

    pub fn current(&self) -> &WinInfo {
        &self.wins[self.selected]
    }
}
