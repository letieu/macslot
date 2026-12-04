use super::apps::AppInfo;
use accessibility::{AXAttribute, AXUIElement, AXUIElementActions, AXUIElementAttributes};
use accessibility_sys::{AXValueGetValue, AXValueRef, kAXValueTypeCGPoint, kAXValueTypeCGSize};
use core_foundation::{
    base::{CFType, TCFType},
    boolean::CFBoolean,
    string::CFString,
};
use objc2_app_kit::{NSApplicationActivationOptions, NSRunningApplication};

#[derive(Clone, Debug)]
pub struct WinInfo {
    pub app: AppInfo,
    pub title: String,
    pub element: AXUIElement,
}

pub fn window_of(app: &AppInfo) -> Vec<WinInfo> {
    let ax = AXUIElement::application(app.pid);

    let Ok(wins) = ax.windows() else {
        println!("not found wins");
        return vec![];
    };

    wins.iter()
        .filter(|w| {
            w.subrole()
                .map(|s| s.to_string() == "AXStandardWindow")
                .unwrap_or(false)
        })
        .map(|w| WinInfo {
            app: app.clone(),
            title: w.title().map(|t| t.to_string()).unwrap_or_default(),
            element: (*w).clone(),
        })
        .collect()
}

/// Frame of the window the user is looking at, in AX screen coordinates
/// (origin at the top-left of the main display, y growing down).
pub fn focused_frame() -> Option<(f64, f64, f64, f64)> {
    #[repr(C)]
    struct Point {
        x: f64,
        y: f64,
    }
    #[repr(C)]
    struct Size {
        width: f64,
        height: f64,
    }

    let win = AXUIElement::system_wide().focused_window().ok()?;
    let pos = win
        .attribute::<CFType>(&AXAttribute::new(&CFString::from_static_string("AXPosition")))
        .ok()?;
    let size = win
        .attribute::<CFType>(&AXAttribute::new(&CFString::from_static_string("AXSize")))
        .ok()?;

    let (mut p, mut s) = (
        Point { x: 0.0, y: 0.0 },
        Size {
            width: 0.0,
            height: 0.0,
        },
    );
    unsafe {
        let ok = AXValueGetValue(
            pos.as_CFTypeRef() as AXValueRef,
            kAXValueTypeCGPoint,
            &mut p as *mut Point as *mut _,
        ) && AXValueGetValue(
            size.as_CFTypeRef() as AXValueRef,
            kAXValueTypeCGSize,
            &mut s as *mut Size as *mut _,
        );
        if !ok {
            return None;
        }
    }

    Some((p.x, p.y, s.width, s.height))
}

pub fn focus(w: &WinInfo) {
    // 1. un-minimize, then raise this specific window
    let _ = w
        .element
        .set_attribute(&AXAttribute::minimized(), CFBoolean::false_value());
    let _ = w.element.raise();

    // 2. make the app frontmost via AX (public API, often enough on newer macOS)
    let app_el = AXUIElement::application(w.app.pid);
    let _ = app_el.set_attribute(&AXAttribute::frontmost(), CFBoolean::true_value());

    // 3. fallback: ask AppKit to activate it
    if let Some(app) = NSRunningApplication::runningApplicationWithProcessIdentifier(w.app.pid) {
        app.activateWithOptions(NSApplicationActivationOptions::ActivateIgnoringOtherApps);
    }
}
