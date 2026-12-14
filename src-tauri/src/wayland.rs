//! WebKitGTK renderer selection before Tauri creates any webviews.
use std::env;

const DISABLE_DMABUF: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";
const FORCE_SHM: &str = "WEBKIT_DMABUF_RENDERER_FORCE_SHM";

pub fn configure_webkit() {
    if env::var("XDG_SESSION_TYPE").as_deref() != Ok("wayland") {
        return;
    }

    let version = tauri::webview_version().unwrap_or_default();
    if let Some(key) = renderer_default(&version, |key| env::var_os(key).is_some()) {
        env::set_var(key, "1");
    }
}

fn renderer_default(version: &str, is_set: impl Fn(&str) -> bool) -> Option<&'static str> {
    // An explicit "0" also overrides the default.
    if is_set(DISABLE_DMABUF) || is_set(FORCE_SHM) {
        return None;
    }

    // On WebKitGTK 2.54+, disabling the renderer can leave all but the
    // repainted regions transparent (#209). Shared memory keeps compositing
    // active while still avoiding hardware DMA-BUF transfers (#178).
    let mut parts = version.split('.').map(str::parse::<u32>);
    match (parts.next(), parts.next()) {
        (Some(Ok(major)), Some(Ok(minor))) if (major, minor) >= (2, 54) => Some(FORCE_SHM),
        _ => Some(DISABLE_DMABUF),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_compositing_on_webkitgtk_2_54_and_later() {
        for version in ["2.54.0", "2.54.3", "2.100.0", "3.0.0"] {
            assert_eq!(renderer_default(version, |_| false), Some(FORCE_SHM));
        }
    }

    #[test]
    fn keeps_the_previous_workaround_for_older_or_unknown_versions() {
        for version in ["2.52.3", "2.53.9", "", "unknown"] {
            assert_eq!(renderer_default(version, |_| false), Some(DISABLE_DMABUF));
        }
    }

    #[test]
    fn respects_either_renderer_override() {
        for version in ["2.52.3", "2.54.3"] {
            for key in [DISABLE_DMABUF, FORCE_SHM] {
                assert_eq!(renderer_default(version, |name| name == key), None);
            }
        }
    }
}
