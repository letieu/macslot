use std::{
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant},
};

use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
    hotkey::{Code, HotKey, Modifiers},
};
use objc2::rc::Retained;
use tao::event_loop::EventLoopProxy;

use crate::{
    config::Config,
    macos::{self, picker_ui::PickerUI, settings_ui::Settings},
    picker::PickerState,
    trigger::{self, Outcome},
};

pub struct App {
    // must outlive registration: dropping the manager unregisters every hotkey
    _manager: GlobalHotKeyManager,
    // owns the menu bar item, whose menu targets this object
    _settings: Retained<Settings>,
    cfg: Rc<RefCell<Config>>,
    hotkeys: Receiver<GlobalHotKeyEvent>,
    picker: Option<PickerState>,
    ui: Option<PickerUI>,
    last_input: Instant,
    key_to_slot: HashMap<u32, char>,
    focused_slot: Option<char>,
}

const PICKER_TIMEOUT: Duration = Duration::from_secs(5);

pub const DIGITS: [char; 10] = ['0', '1', '2', '3', '4', '5', 'a', 's', 'd', 'f'];

fn char_to_code(c: char) -> Code {
    match c {
        '0' => Code::Digit0,
        '1' => Code::Digit1,
        '2' => Code::Digit2,
        '3' => Code::Digit3,
        '4' => Code::Digit4,
        '5' => Code::Digit5,
        'a' => Code::KeyA,
        's' => Code::KeyS,
        'd' => Code::KeyD,
        'f' => Code::KeyF,
        _ => panic!("Unsupported key: {c}"),
    }
}

impl App {
    pub fn new(cfg: Config, proxy: EventLoopProxy<()>) -> Self {
        let manager = GlobalHotKeyManager::new().unwrap();
        let mut key_to_slot: HashMap<u32, char> = HashMap::new();

        for char in DIGITS.iter() {
            let code = char_to_code(*char);
            let hk = HotKey::new(Some(Modifiers::ALT), code);
            // let configured = cfg.slots.get(
            match manager.register(hk) {
                Ok(_) => {
                    key_to_slot.insert(hk.id(), *char);
                }
                Err(e) => {
                    eprintln!("failed to register key: {}", e);
                }
            }
        }

        // wake the event loop instead of polling, so a hotkey acts at once
        let (tx, hotkeys) = mpsc::channel();
        GlobalHotKeyEvent::set_event_handler(Some(move |event| {
            let _ = tx.send(event);
            let _ = proxy.send_event(());
        }));

        let cfg = Rc::new(RefCell::new(cfg));
        let mtm = objc2::MainThreadMarker::new().expect("app must start on the main thread");
        let settings = Settings::new(mtm, cfg.clone());

        Self {
            _manager: manager,
            _settings: settings,
            cfg,
            hotkeys,
            picker: None,
            ui: None,
            last_input: Instant::now(),
            key_to_slot,
            focused_slot: None,
        }
    }

    fn handle_slot(&mut self, slot: char) {
        self.last_input = Instant::now();

        let cycle = matches!(&self.picker, Some(p) if p.slot == slot);
        if cycle {
            self.picker.as_mut().unwrap().next();
            self.render();
        } else {
            self.close_picker();
            let outcome = trigger::trigger(slot, &self.cfg.borrow());
            match outcome {
                Outcome::Pick(wins) => {
                    let advance = self.focused_slot == Some(slot);
                    self.open_picker(PickerState::new(slot, wins, advance));
                }
                Outcome::Nothing => {}
                Outcome::Focused => {
                    self.focused_slot = Some(slot);
                }
            }
        }
    }

    fn open_picker(&mut self, state: PickerState) {
        self.picker = Some(state);
        self.last_input = Instant::now();
        self.render();
    }

    fn close_picker(&mut self) {
        if self.picker.take().is_none() {
            return;
        }
        self.hide_ui();
    }

    fn confirm(&mut self) {
        let Some(state) = self.picker.take() else {
            return;
        };
        // raise the window before the panel goes away, or the desktop flashes in between
        macos::windows::focus(state.current());
        self.hide_ui();
        self.focused_slot = Some(state.slot);
    }

    pub fn tick(&mut self) {
        while let Ok(ev) = self.hotkeys.try_recv() {
            if ev.state == HotKeyState::Pressed {
                if let Some(&slot) = self.key_to_slot.get(&ev.id) {
                    self.handle_slot(slot);
                }
            }
        }

        if self.picker.is_some() {
            if !macos::keys::alt_down() {
                self.confirm();
            // auto-close so the swallowed keys can never get stuck
            } else if self.last_input.elapsed() > PICKER_TIMEOUT {
                self.close_picker();
            }
        }
    }

    /// The picker is waiting for the alt key to come up, which no event reports.
    pub fn waiting_for_release(&self) -> bool {
        self.picker.is_some()
    }

    fn render(&mut self) {
        let Some(p) = &self.picker else {
            return;
        };

        let rows: Vec<String> = p
            .wins
            .iter()
            .map(|w| format!("{}  ·  {}", w.app.name, w.title))
            .collect();

        self.ui
            .get_or_insert_with(PickerUI::new)
            .show(&rows, p.selected);
    }

    fn hide_ui(&self) {
        if let Some(ui) = &self.ui {
            ui.hide();
        }
    }
}
