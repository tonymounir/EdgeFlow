//! Windows trust boundaries. Imported profiles contain data, never launch targets.
use crate::settings::{ClickAction, Settings};
use windows::core::PCWSTR;
use windows::Win32::{
    Storage::FileSystem::GetDriveTypeW,
    System::{SystemInformation::GetSystemDirectoryW, WindowsProgramming::DRIVE_FIXED},
};

pub fn system_editor() -> Option<std::path::PathBuf> {
    let mut dir = [0u16; 512];
    let n = unsafe { GetSystemDirectoryW(Some(&mut dir)) } as usize;
    if n == 0 || n >= dir.len() {
        return None;
    }
    Some(std::path::PathBuf::from(String::from_utf16(&dir[..n]).ok()?).join("notepad.exe"))
}

pub fn local_exe(path: &str) -> bool {
    let b = path.as_bytes();
    if b.len() < 8
        || !b[0].is_ascii_alphabetic()
        || &b[1..3] != b":\\"
        || path[3..].contains([':', '/', '"', '*', '?', '<', '>', '|'])
        || path.chars().any(char::is_control)
        || path[3..]
            .split('\\')
            .any(|s| s.is_empty() || s.ends_with([' ', '.']))
        || !path.to_ascii_lowercase().ends_with(".exe")
    {
        return false;
    }
    let root = [b[0] as u16, 58, 92, 0];
    unsafe { GetDriveTypeW(PCWSTR(root.as_ptr())) == DRIVE_FIXED }
}

pub fn website(text: &str) -> Option<String> {
    if text.len() > 2048
        || text
            .chars()
            .any(|c| c.is_control() || matches!(c, '\\' | '"' | '<' | '>'))
    {
        return None;
    }
    let url = crate::settings::web_address(text);
    let authority = url
        .strip_prefix("https://")?
        .split(['/', '?', '#'])
        .next()?;
    let host = match authority.split_once(':') {
        Some((name, port)) if port.parse::<u16>().is_ok_and(|n| n != 0) => name,
        Some(_) => return None,
        None => authority,
    };
    if host.is_empty()
        || host.len() > 253
        || host.split('.').any(|part| {
            part.is_empty()
                || part.len() > 63
                || part.starts_with('-')
                || part.ends_with('-')
                || !part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
    {
        return None;
    }
    Some(url)
}

pub fn review(settings: &Settings) -> Result<Vec<String>, &'static str> {
    let mut keys = std::collections::BTreeSet::new();
    let mut add = |key: &str| {
        if key.len() > 40
            || !key.bytes().all(|b| b.is_ascii_graphic() || b == b' ')
            || !crate::keys::parse_shortcut(key).is_some_and(|(_, mods)| mods.len() <= 4)
        {
            return Err("An invalid shortcut was found. Nothing was imported.");
        }
        keys.insert(key.to_owned());
        if keys.len() > 20 {
            return Err("Too many distinct shortcuts to review. Nothing was imported.");
        }
        Ok(())
    };
    if settings.apps.len() > 128 {
        return Err("A profile may contain up to 128 apps.");
    }
    for section in settings
        .sections
        .values()
        .chain(settings.apps.iter().flat_map(|a| a.sections.values()))
    {
        let mut next = Some(section);
        while let Some(zone) = next {
            next = zone.second_half.as_deref();
            for key in zone.forward.iter().chain(zone.back.iter()) {
                add(key)?;
            }
            for spec in zone.clicks.iter().chain(std::iter::once(&zone.long_press)) {
                if !spec.steps.is_empty()
                    || matches!(
                        spec.action,
                        ClickAction::Several
                            | ClickAction::App
                            | ClickAction::Url
                            | ClickAction::Command
                    )
                {
                    return Err("For safety, profiles with programs, websites, commands or action sequences cannot be imported. Set up trusted apps, HTTPS websites or sequences in the editor.");
                }
                if spec.action == ClickAction::Keys {
                    add(spec.value.as_deref().unwrap_or(""))?;
                }
            }
        }
    }
    Ok(keys.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{self, ClickSpec, Section};
    #[test]
    fn only_https_targets() {
        assert_eq!(
            website("example.org/a").as_deref(),
            Some("https://example.org/a")
        );
        for s in [
            "http://example.org",
            "ms-settings:display",
            r"C:\file.exe",
            "https://a@b",
            "file:///x",
            "https://a\0b",
            r"\\server\share",
            "https:///missing",
        ] {
            assert!(website(s).is_none());
        }
    }
    #[test]
    fn app_paths_must_be_explicit() {
        for s in [
            "app.exe",
            r"\\server\app.exe",
            r"C:\app.lnk",
            r"C:\app.exe:other.exe",
            r"C:\..\app.exe",
            "C:\\a\0b.exe",
        ] {
            assert!(!local_exe(s));
        }
        assert!(local_exe(system_editor().unwrap().to_str().unwrap()));
    }
    #[test]
    fn review_nested_actions() {
        for json in [
            r#"{"sections":{"left":{"secondHalf":{"clicks":[{"do":"url","value":"example.org"}]}}}}"#,
            r#"{"sections":{"topLeft":{"longPress":{"do":"app","value":"test.exe"}}}}"#,
            r#"{"sections":{},"apps":[{"app":"test","sections":{"topLeft":{"clicks":[{"do":"command"}]}}}]}"#,
            r#"{"sections":{"topLeft":{"clicks":[{"do":"mute","steps":[{"do":"keys","value":"Ctrl+V"}]}]}}}"#,
        ] {
            assert!(review(&settings::import(json, &Settings::default()).unwrap()).is_err());
        }
    }
    #[test]
    fn review_shortcuts_without_truncation() {
        let mut s = Settings::default();
        s.section_mut(Section::TopLeft).long_press = ClickSpec::with(ClickAction::Keys, "Ctrl+Esc");
        s.section_mut(Section::Left).back = Some("Alt+Left".into());
        let keys = review(&s).unwrap();
        assert!(keys.contains(&"Ctrl+Esc".to_string()) && keys.contains(&"Alt+Left".to_string()));
        s.section_mut(Section::Left).back = Some("Ctrl+\0Esc".into());
        assert!(review(&s).is_err());
    }
    #[test]
    fn oversized_profile_is_rejected() {
        assert!(settings::import(&" ".repeat(1048577), &Settings::default())
            .unwrap_err()
            .contains("1 MiB"));
    }
}

#[cfg(test)]
#[test]
fn supplied_profiles_pass_import_review() {
    if let Some(dir) = std::env::var_os("EDGEFLOW_TEST_PROFILES") {
        for name in ["Mac-and-iPad.json", "iPad-navigation.json"] {
            let path = std::path::Path::new(&dir).join(name);
            let data = crate::settings::read_limited(&path).unwrap();
            let new = crate::settings::import(&data, &Settings::default()).unwrap();
            assert!(!review(&new).unwrap().is_empty());
        }
    }
}
