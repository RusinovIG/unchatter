//! Only Rust selects a release, its download URL and the verification key.
use semver::Version;
use std::{fs, path::PathBuf, sync::Mutex, time::Duration};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_updater::{Update, UpdaterExt};

const REPO: &str = "RusinovIG/unchatter";
pub const KEY: &str = match option_env!("UNCHATTER_UPDATE_PUBLIC_KEY") {
    Some(key) => key,
    None => "",
};

#[derive(serde::Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}
#[derive(serde::Deserialize)]
struct Asset {
    name: String,
}

fn channel(v: &Version) -> Option<u8> {
    if v.pre.is_empty() {
        return Some(0);
    }
    let (kind, n) = v.pre.split_once('.')?;
    n.parse::<u64>().ok()?;
    match kind {
        "rc" => Some(1),
        "beta" => Some(2),
        "alpha" => Some(3),
        _ => None,
    }
}

fn candidate(current: &Version, releases: Vec<Release>) -> Option<Version> {
    let allowed = channel(current)?;
    releases
        .into_iter()
        .filter_map(|r| {
            if r.draft || !r.assets.iter().any(|a| a.name == "latest.json") {
                return None;
            }
            let v = Version::parse(r.tag_name.strip_prefix('v')?).ok()?;
            if &v <= current
                || !v.build.is_empty()
                || channel(&v)? > allowed
                || (r.prerelease && v.pre.is_empty())
            {
                return None;
            }
            Some(v)
        })
        .max()
}

async fn discover(
    app: &AppHandle,
) -> Result<Option<Update>, Box<dyn std::error::Error + Send + Sync>> {
    let releases = reqwest::Client::builder()
        .user_agent("Unchatter")
        .timeout(Duration::from_secs(20))
        .build()?
        .get(format!(
            "https://api.github.com/repos/{REPO}/releases?per_page=100"
        ))
        .send()
        .await?
        .error_for_status()?
        .json::<Vec<Release>>()
        .await?;
    let Some(version) = candidate(&app.package_info().version, releases) else {
        return Ok(None);
    };
    let base = format!("https://github.com/{REPO}/releases/download/v{version}");
    let update = app
        .updater_builder()
        .endpoints(vec![format!("{base}/latest.json").parse()?])?
        .timeout(Duration::from_secs(120))
        .build()?
        .check()
        .await?
        .ok_or("Missing update")?;
    if update.version != version.to_string()
        || update.download_url.as_str() != format!("{base}/Unchatter.app.tar.gz")
    {
        return Err("Unexpected release metadata".into());
    }
    Ok(Some(update))
}

#[derive(Default, Clone, serde::Serialize)]
pub struct View {
    current: String,
    enabled: bool,
    automatic: bool,
    busy: bool,
    message: String,
    available: Option<String>,
}
pub struct Updates {
    menu: tauri::menu::MenuItem<tauri::Wry>,
    path: PathBuf,
    inner: Mutex<(View, Option<Update>)>,
}
impl Updates {
    pub fn view(&self) -> View {
        self.inner.lock().unwrap().0.clone()
    }
}

pub fn start(app: &AppHandle, path: PathBuf, menu: tauri::menu::MenuItem<tauri::Wry>) {
    let current = &app.package_info().version;
    let enabled = !KEY.trim().is_empty() && channel(current).is_some();
    let automatic = enabled && !path.exists();
    let view = View {
        current: current.to_string(),
        enabled,
        automatic,
        ..View::default()
    };
    app.manage(Updates {
        menu: menu.clone(),
        path,
        inner: Mutex::new((view, None)),
    });
    if !enabled {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            if app.state::<Updates>().view().automatic {
                let _ = check_updates(app.clone()).await;
            }
            tokio::time::sleep(Duration::from_secs(24 * 60 * 60)).await;
        }
    });
    let _ = menu.set_enabled(true);
}

#[tauri::command]
pub fn automatic_updates(state: State<Updates>, enabled: bool) -> Result<(), String> {
    let mut inner = state.inner.lock().unwrap();
    if !inner.0.enabled {
        return Err("Updates unavailable".into());
    }
    if enabled {
        if state.path.exists() {
            fs::remove_file(&state.path).map_err(|e| e.to_string())?;
        }
    } else {
        fs::create_dir_all(state.path.parent().unwrap()).map_err(|e| e.to_string())?;
        fs::write(&state.path, b"off").map_err(|e| e.to_string())?;
    }
    inner.0.automatic = enabled;
    Ok(())
}

#[tauri::command]
pub async fn check_updates(app: AppHandle) -> Result<(), String> {
    let state = app.state::<Updates>();
    {
        let mut inner = state.inner.lock().unwrap();
        if !inner.0.enabled || inner.0.busy {
            return Err("Update check unavailable".into());
        }
        inner.0.busy = true;
        inner.0.message = "Checking for updates…".into();
    }
    let result = discover(&app).await;
    let mut inner = state.inner.lock().unwrap();
    inner.0.busy = false;
    match result {
        Ok(next) => {
            inner.0.available = next.as_ref().map(|u| u.version.clone());
            inner.0.message = if next.is_some() {
                "Ready to install"
            } else {
                "You’re up to date"
            }
            .into();
            inner.1 = next;
        }
        Err(_) => inner.0.message = "Couldn’t check for updates. Try again later.".into(),
    }
    let title = inner
        .0
        .available
        .as_ref()
        .map(|v| format!("Update to {v}…"))
        .unwrap_or_else(|| "Check for updates…".into());
    drop(inner);
    let _ = state.menu.set_text(title);
    Ok(())
}

#[tauri::command]
pub async fn install_update(app: AppHandle, version: String) -> Result<(), String> {
    let state = app.state::<Updates>();
    let update = {
        let mut inner = state.inner.lock().unwrap();
        if inner.0.busy || inner.0.available.as_ref() != Some(&version) {
            return Err("Check for updates again.".into());
        }
        let update = inner.1.clone().ok_or("No pending update")?;
        inner.0.busy = true;
        inner.0.message = "Downloading and verifying…".into();
        update
    };
    if update.download_and_install(|_, _| {}, || {}).await.is_ok() {
        app.restart();
    }
    let mut inner = state.inner.lock().unwrap();
    inner.0.busy = false;
    inner.0.message =
        "Couldn’t install the update. Check your connection and Applications folder permissions."
            .into();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn release(tag: &str) -> Release {
        Release {
            tag_name: tag.into(),
            prerelease: tag.contains('-'),
            draft: false,
            assets: vec![Asset {
                name: "latest.json".into(),
            }],
        }
    }
    #[test]
    fn channels_exclude_tests_drafts_and_downgrades() {
        let select = |version: &str| {
            let mut list = vec![
                release("v0.2.0"),
                release("v0.3.0-beta.1"),
                release("v0.4.0-alpha.2"),
                release("v9.0.0-test.1"),
                release("v9.0.0"),
                release("v8.0.0"),
            ];
            list[4].draft = true;
            list[5].assets.clear();
            candidate(&version.parse().unwrap(), list).map(|v| v.to_string())
        };
        assert_eq!(select("0.1.0").as_deref(), Some("0.2.0"));
        assert_eq!(select("0.1.0-beta.1").as_deref(), Some("0.3.0-beta.1"));
        assert_eq!(select("0.1.0-alpha.1").as_deref(), Some("0.4.0-alpha.2"));
        assert_eq!(select("0.2.0"), None);
        assert_eq!(select("0.1.0-test.1"), None);
    }
}
