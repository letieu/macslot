use super::apps::AppInfo;
use accessibility::{AXUIElement, AXUIElementAttributes};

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
