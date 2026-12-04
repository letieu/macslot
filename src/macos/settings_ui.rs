//! Settings window, reached from the menu bar item: one pull-down per slot
//! with every app ticked on or off. Changes are saved immediately.

use std::{cell::RefCell, rc::Rc};

use objc2::{
    ClassType, DefinedClass, MainThreadMarker, MainThreadOnly, define_class,
    rc::Retained,
    runtime::{AnyObject, Sel},
    sel,
};
use objc2_app_kit::{
    NSApplication, NSBackingStoreType, NSControlStateValueOff, NSControlStateValueOn, NSImage,
    NSMenu, NSMenuItem, NSModalResponseOK, NSOpenPanel, NSPopUpButton, NSStatusBar,
    NSVariableStatusItemLength, NSView, NSWindow, NSWindowStyleMask,
};
use objc2_foundation::{NSArray, NSBundle, NSObject, NSPoint, NSRect, NSSize, NSString, NSURL};

use crate::{
    config::{self, Config},
    macos::apps,
    app,
};

const WIDTH: f64 = 420.0;
const ROW_H: f64 = 32.0;
const PAD: f64 = 12.0;
// ten keys: ⌥0 through ⌥5, then ⌥a ⌥s ⌥d ⌥f
const HEIGHT: f64 = 10.0 * ROW_H + 2.0 * PAD;

pub struct Ivars {
    cfg: Rc<RefCell<Config>>,
    window: RefCell<Option<Retained<NSWindow>>>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements and this class has no `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    pub struct Settings;

    impl Settings {
        #[unsafe(method(openSettings:))]
        fn open_settings(&self, _sender: &AnyObject) {
            self.open();
        }

        #[unsafe(method(toggleApp:))]
        fn toggle_app(&self, sender: &NSMenuItem) {
            let id = sender
                .representedObject()
                .and_then(|o| o.downcast_ref::<NSString>().map(|s| s.to_string()));
            let Some(id) = id else {
                return;
            };
            let Some(&slot) = app::DIGITS.get(sender.tag() as usize) else {
                return;
            };
            self.edit(slot, &id);
        }

        #[unsafe(method(chooseApp:))]
        fn choose_app(&self, sender: &NSMenuItem) {
            let Some(mtm) = MainThreadMarker::new() else {
                return;
            };
            let Some(&slot) = app::DIGITS.get(sender.tag() as usize) else {
                return;
            };
            let panel = NSOpenPanel::openPanel(mtm);
            panel.setCanChooseFiles(true);
            panel.setCanChooseDirectories(false);
            panel.setAllowsMultipleSelection(true);
            panel.setMessage(Some(&NSString::from_str("Pick the apps for this slot")));
            panel.setDirectoryURL(Some(&NSURL::fileURLWithPath_isDirectory(
                &NSString::from_str("/Applications"),
                true,
            )));
            let app_type = NSString::from_str("app");
            #[allow(deprecated)]
            panel.setAllowedFileTypes(Some(&NSArray::from_slice(&[&*app_type])));
            if panel.runModal() != NSModalResponseOK {
                return;
            }
            for url in panel.URLs().iter() {
                if let Some(id) = NSBundle::bundleWithURL(&url).and_then(|b| b.bundleIdentifier())
                {
                    self.edit(slot, &id.to_string());
                }
            }
        }

        #[unsafe(method(refreshLater:))]
        fn refresh_later(&self, _unused: &AnyObject) {
            self.refresh();
        }

        #[unsafe(method(openAccessibility:))]
        fn open_accessibility(&self, _sender: &AnyObject) {
            crate::macos::permission::open_accessibility_settings();
        }

        #[unsafe(method(quitMacSlot:))]
        fn quit(&self, _sender: &AnyObject) {
            std::process::exit(0);
        }
    }
);

impl Settings {
    pub fn new(mtm: MainThreadMarker, cfg: Rc<RefCell<Config>>) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {
            cfg,
            window: RefCell::new(None),
        });
        let this: Retained<Self> = unsafe { objc2::msg_send![super(this), init] };
        this.install_status_item(mtm);
        this
    }

    fn install_status_item(&self, mtm: MainThreadMarker) {
        let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
        if let Some(button) = item.button(mtm) {
            button.setImage(NSImage::imageWithSystemSymbolName_accessibilityDescription(
                &NSString::from_str("rectangle.on.rectangle"),
                Some(&NSString::from_str("MacSlot")),
            )
            .as_deref());
        }

        let menu = NSMenu::new(mtm);
        menu.setAutoenablesItems(false);
        menu.addItem(&self.menu_item(mtm, "Settings…", sel!(openSettings:), ","));
        menu.addItem(&self.menu_item(
            mtm,
            "Accessibility Permission…",
            sel!(openAccessibility:),
            "",
        ));
        menu.addItem(&NSMenuItem::separatorItem(mtm));
        menu.addItem(&self.menu_item(mtm, "Quit MacSlot", sel!(quitMacSlot:), "q"));
        item.setMenu(Some(&menu));
    }

    fn menu_item(
        &self,
        mtm: MainThreadMarker,
        title: &str,
        action: Sel,
        key: &str,
    ) -> Retained<NSMenuItem> {
        let item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &NSString::from_str(title),
                Some(action),
                &NSString::from_str(key),
            )
        };
        unsafe { item.setTarget(Some(self.as_any())) };
        item
    }

    /// This object as Objective-C sees it, for target/action.
    fn as_any(&self) -> &AnyObject {
        ClassType::as_super(ClassType::as_super(self))
    }

    fn edit(&self, slot: char, bundle_id: &str) {
        let mut cfg = self.ivars().cfg.borrow_mut();
        cfg.toggle(slot, bundle_id);
        cfg.save();
        drop(cfg);
        // rebuild after the menu closes; it is the thing we are about to replace
        unsafe {
            let _: () = objc2::msg_send![
                self,
                performSelector: sel!(refreshLater:),
                withObject: None::<&AnyObject>,
                afterDelay: 0.0f64
            ];
        }
    }

    fn open(&self) {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let window = self.window(mtm);
        self.refresh();
        // a menu bar app is not frontmost, so ask for it before showing the window
        NSApplication::sharedApplication(mtm).activate();
        window.makeKeyAndOrderFront(None);
    }

    fn window(&self, mtm: MainThreadMarker) -> Retained<NSWindow> {
        if let Some(window) = self.ivars().window.borrow().as_ref() {
            return window.clone();
        }

        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(WIDTH, HEIGHT)),
                NSWindowStyleMask::Titled | NSWindowStyleMask::Closable,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        window.setTitle(&NSString::from_str("MacSlot"));
        unsafe { window.setReleasedWhenClosed(false) };
        window.center();
        self.ivars().window.replace(Some(window.clone()));
        window
    }

    fn refresh(&self) {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let window = self.window(mtm);
        let root = NSView::new(mtm);
        root.setFrame(NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(WIDTH, HEIGHT),
        ));

        let running = apps::running_apps();
        let cfg = self.ivars().cfg.borrow();

        for (i, slot) in app::DIGITS.iter().enumerate() {
            let own = cfg.slots.get(slot).cloned().unwrap_or_default();

            let mut choices: Vec<(String, String)> = running
                .iter()
                .map(|a| (a.bundle_id.clone(), a.name.clone()))
                .collect();
            for id in own.iter().filter(|id| *id != config::REMAINING) {
                if !choices.iter().any(|(c, _)| c == id) {
                    choices.push((id.clone(), apps::name_for(id)));
                }
            }
            choices.sort_by_key(|(_, name)| name.to_lowercase());

            let owns_remaining = cfg.wants_remaining(*slot);
            let mut names: Vec<String> = own
                .iter()
                .filter(|id| *id != config::REMAINING)
                .map(|id| apps::name_for(id))
                .collect();
            if owns_remaining {
                names.push("Remaining".to_string());
            }
            let title = if names.is_empty() {
                "—".to_string()
            } else {
                names.join(", ")
            };

            let button = NSPopUpButton::initWithFrame_pullsDown(
                NSPopUpButton::alloc(mtm),
                NSRect::new(
                    NSPoint::new(PAD, HEIGHT - PAD - (i as f64 + 1.0) * ROW_H),
                    NSSize::new(WIDTH - 2.0 * PAD, ROW_H - 6.0),
                ),
                true,
            );
            button.setAutoenablesItems(false);
            let menu = button.menu().expect("pop-up button owns a menu");
            // in a pull-down the first item is the button title, not a menu row
            menu.addItem(&self.plain_item(mtm, &format!("⌥{slot}   {title}")));
            menu.addItem(&NSMenuItem::separatorItem(mtm));

            let remaining = self.menu_item(mtm, "Remaining windows", sel!(toggleApp:), "");
            remaining.setTag(i as isize);
            remaining.setState(if owns_remaining {
                NSControlStateValueOn
            } else {
                NSControlStateValueOff
            });
            unsafe {
                remaining.setRepresentedObject(Some(&*NSString::from_str(config::REMAINING)))
            };
            menu.addItem(&remaining);
            menu.addItem(&NSMenuItem::separatorItem(mtm));

            for (id, name) in choices {
                let item = self.menu_item(mtm, &name, sel!(toggleApp:), "");
                item.setTag(i as isize);
                item.setState(if own.contains(&id) {
                    NSControlStateValueOn
                } else {
                    NSControlStateValueOff
                });
                unsafe { item.setRepresentedObject(Some(&*NSString::from_str(&id))) };
                menu.addItem(&item);
            }

            menu.addItem(&NSMenuItem::separatorItem(mtm));
            let choose = self.menu_item(mtm, "Choose Application…", sel!(chooseApp:), "");
            choose.setTag(i as isize);
            menu.addItem(&choose);

            root.addSubview(&button);
        }

        window.setContentView(Some(&root));
    }

    fn plain_item(&self, mtm: MainThreadMarker, title: &str) -> Retained<NSMenuItem> {
        unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &NSString::from_str(title),
                None,
                &NSString::from_str(""),
            )
        }
    }
}
