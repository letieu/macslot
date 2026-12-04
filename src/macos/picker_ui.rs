//! The picker popup: a borderless panel listing one slot's windows.

use std::cell::RefCell;

use objc2::{MainThreadMarker, MainThreadOnly, rc::Retained};
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSFloatingWindowLevel, NSFont, NSLineBreakMode, NSEvent, NSPanel,
    NSScreen, NSTextField, NSView, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::kCACornerCurveContinuous;

const WIDTH: f64 = 460.0;
const ROW_H: f64 = 26.0;
const TEXT_H: f64 = 17.0;
const PAD: f64 = 6.0;
const RADIUS: f64 = 10.0;

pub struct PickerUI {
    panel: Retained<NSPanel>,
    root: Retained<NSView>,
    background: Retained<NSView>,
    highlight: Retained<NSView>,
    labels: RefCell<Vec<Retained<NSTextField>>>,
}

impl PickerUI {
    pub fn new() -> Self {
        let mtm = MainThreadMarker::new().expect("picker UI must be created on the main thread");

        let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
            NSPanel::alloc(mtm),
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(WIDTH, 0.0)),
            NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
            NSBackingStoreType::Buffered,
            false,
        );
        panel.setLevel(NSFloatingWindowLevel);
        panel.setOpaque(false);
        panel.setBackgroundColor(Some(&NSColor::clearColor()));
        panel.setHasShadow(true);
        panel.setHidesOnDeactivate(false);
        panel.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::FullScreenAuxiliary,
        );
        // keyboard-only popup; clicks should reach whatever is underneath
        panel.setIgnoresMouseEvents(true);

        let root = NSView::new(mtm);
        let background = rounded(
            mtm,
            &NSColor::windowBackgroundColor().colorWithAlphaComponent(0.95),
            RADIUS,
        );
        root.addSubview(&background);
        // the accent and label colors resolve to inactive grey in a panel that
        // never becomes key, so the highlight uses plain system blue
        let highlight = rounded(mtm, &NSColor::systemBlueColor(), 6.0);
        root.addSubview(&highlight);
        panel.setContentView(Some(&root));

        Self {
            panel,
            root,
            background,
            highlight,
            labels: RefCell::new(vec![]),
        }
    }

    pub fn show(&self, rows: &[String], selected: usize) {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };

        let height = rows.len() as f64 * ROW_H + 2.0 * PAD;
        // nothing moves while the user cycles, so only reframe when reopening
        if !self.panel.isVisible() || height != self.root.frame().size.height {
            let size = NSSize::new(WIDTH, height);
            self.root
                .setFrame(NSRect::new(NSPoint::new(0.0, 0.0), size));
            self.background
                .setFrame(NSRect::new(NSPoint::new(0.0, 0.0), size));

            let (mut x, mut y) = match center_of_front_window(mtm, height) {
                // centred in the window the user is looking at
                Some((cx, cy)) => (cx, cy),
                // no window to anchor to: drop it just under the cursor
                None => {
                    let mouse = NSEvent::mouseLocation();
                    (mouse.x - 24.0, mouse.y - 24.0 - height)
                }
            };
            if let Some(f) = screen_for(mtm, x + WIDTH / 2.0, y + height / 2.0)
                .map(|s| s.visibleFrame())
            {
                x = x.clamp(f.origin.x, f.origin.x + f.size.width - WIDTH);
                y = y.clamp(f.origin.y, f.origin.y + f.size.height - height);
            }

            self.panel
                .setFrame_display(NSRect::new(NSPoint::new(x, y), size), true);
            self.panel.invalidateShadow();
            self.panel.orderFrontRegardless();
        }

        let font = NSFont::systemFontOfSize(13.0);
        let normal = NSColor::labelColor();
        let on_accent = NSColor::whiteColor();

        let mut labels = self.labels.borrow_mut();
        while labels.len() < rows.len() {
            let label = NSTextField::labelWithString(&NSString::from_str(""), mtm);
            label.setFont(Some(&font));
            label.setUsesSingleLineMode(true);
            label.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
            self.root.addSubview(&label);
            labels.push(label);
        }

        for (i, label) in labels.iter().enumerate() {
            if i >= rows.len() {
                label.setHidden(true);
                continue;
            }
            label.setHidden(false);
            label.setStringValue(&NSString::from_str(&rows[i]));
            label.setFrame(NSRect::new(
                NSPoint::new(PAD + 10.0, row_top(height, i) + (ROW_H - TEXT_H) / 2.0),
                NSSize::new(WIDTH - 2.0 * PAD - 20.0, TEXT_H),
            ));
            label.setTextColor(Some(if i == selected { &on_accent } else { &normal }));
        }

        self.highlight.setHidden(selected >= rows.len());
        self.highlight.setFrame(NSRect::new(
            NSPoint::new(PAD, row_top(height, selected)),
            NSSize::new(WIDTH - 2.0 * PAD, ROW_H),
        ));
    }

    pub fn hide(&self) {
        self.panel.orderOut(None);
    }
}

fn row_top(height: f64, row: usize) -> f64 {
    height - PAD - (row as f64 + 1.0) * ROW_H
}

/// A view that paints a rounded, squircle-cornered colour.
fn rounded(mtm: MainThreadMarker, color: &NSColor, radius: f64) -> Retained<NSView> {
    let view = NSView::new(mtm);
    view.setWantsLayer(true);
    if let Some(layer) = view.layer() {
        layer.setBackgroundColor(Some(&color.CGColor()));
        layer.setCornerRadius(radius);
        layer.setCornerCurve(unsafe { kCACornerCurveContinuous });
        layer.setMasksToBounds(true);
    }
    view
}

/// Bottom-left origin position that centres a `height`-tall panel in the front window.
fn center_of_front_window(mtm: MainThreadMarker, height: f64) -> Option<(f64, f64)> {
    let (x, y, w, h) = crate::macos::windows::focused_frame()?;
    // AX screens start at the top-left of the main display; AppKit at its bottom-left.
    let flip = NSScreen::screens(mtm).firstObject()?.frame().size.height;
    Some((
        x + w / 2.0 - WIDTH / 2.0,
        flip - y - h / 2.0 - height / 2.0,
    ))
}

/// The screen a point falls on, defaulting to the one with the menu bar.
fn screen_for(mtm: MainThreadMarker, x: f64, y: f64) -> Option<Retained<NSScreen>> {
    let inside = |s: &NSScreen| {
        let f = s.frame();
        (f.origin.x..f.origin.x + f.size.width).contains(&x)
            && (f.origin.y..f.origin.y + f.size.height).contains(&y)
    };
    NSScreen::screens(mtm)
        .iter()
        .find(|s| inside(s))
        .or_else(|| NSScreen::mainScreen(mtm))
}
