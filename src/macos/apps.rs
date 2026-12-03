use objc2_app_kit::{NSApplicationActivationPolicy, NSWorkspace};

#[derive(Clone, Debug)]
pub struct AppInfo {
    pub pid: i32,
    pub bundle_id: String,
    pub name: String,
}

pub fn running_apps() -> Vec<AppInfo> {
    let ws = NSWorkspace::sharedWorkspace();
    ws.runningApplications()
        .iter()
        .filter(|a| a.activationPolicy() == NSApplicationActivationPolicy::Regular)
        .filter_map(|a| {
            Some(AppInfo {
                pid: a.processIdentifier(),
                bundle_id: a.bundleIdentifier()?.to_string(),
                name: a.localizedName()?.to_string(),
            })
        })
        .collect()
}
