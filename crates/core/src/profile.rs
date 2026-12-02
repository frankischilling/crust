//! Names a separate desktop profile without changing the default storage layout.
use directories::ProjectDirs;
use std::sync::OnceLock;

static PROFILE: OnceLock<Option<String>> = OnceLock::new();

pub fn initialize() -> Result<(), &'static str> {
    let name = match std::env::var_os("CRUST_PROFILE") {
        None => None,
        Some(raw) => {
            let value = raw.to_str().unwrap_or_default();
            if value.is_empty()
                || value.len() > 40
                || !value
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            {
                return Err("Use 1 to 40 letters, digits or hyphens for CRUST_PROFILE.");
            }
            Some(value.to_ascii_lowercase())
        }
    };
    PROFILE
        .set(name)
        .map_err(|_| "The desktop profile is already open.")
}

pub fn name() -> Option<&'static str> {
    PROFILE.get().and_then(|value| value.as_deref())
}

pub fn directories() -> Option<ProjectDirs> {
    match name() {
        Some(name) => ProjectDirs::from("dev", "crust", &format!("crust-{name}")),
        None => ProjectDirs::from("dev", "crust", "crust"),
    }
}

pub fn window_directories() -> Option<ProjectDirs> {
    match name() {
        Some(_) => directories(),
        None => ProjectDirs::from("", "", "crust"),
    }
}
