use objc2_app_kit::{NSApplicationActivationPolicy, NSWorkspace};
use objc2_foundation::NSString;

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

pub fn launch(bundle_id: &str) {
    // simplest and most portable: shell out to `open`
    let _ = std::process::Command::new("open")
        .args(["-b", bundle_id])
        .spawn();
}

/// Display name from the app bundle on disk, falling back to the bundle id.
pub fn name_for(bundle_id: &str) -> String {
    NSWorkspace::sharedWorkspace()
        .URLForApplicationWithBundleIdentifier(&NSString::from_str(bundle_id))
        .and_then(|url| url.lastPathComponent())
        .map(|name| name.to_string().trim_end_matches(".app").to_string())
        .unwrap_or_else(|| bundle_id.to_string())
}
