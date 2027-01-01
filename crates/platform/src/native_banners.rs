//! Temporary, per-user ShowBanner overrides. Never touch Enabled or notification history.
use crate::util::{data_dir, reg_bytes, reg_keys, reg_u32};
use std::collections::BTreeMap;
use windows::core::{w, HSTRING};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows::Win32::System::Registry::*;

const ROOT: &str = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";
type Saved = BTreeMap<String, Option<u32>>;

fn app(id: &str) -> bool {
    let name = id.to_ascii_lowercase();
    !id.is_empty()
        && !id.contains(['\\', '/'])
        && !id.chars().any(char::is_control)
        && !["windows.systemtoast", "windows.security", "microsoft.windows.", "microsoft.sechealth", "windows.defender", "microsoft.windowsalarms"].iter().any(|s| name.starts_with(s))
}

fn path(id: &str) -> String {
    format!(r"{ROOT}\{id}")
}

fn load() -> Option<Saved> {
    match std::fs::read_to_string(data_dir().join("native-banners.txt")) {
        Ok(text) => parse(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(Saved::new()),
        _ => None,
    }
}

fn parse(text: &str) -> Option<Saved> {
    text.lines()
        .map(|line| {
            let (old, id) = line.split_once('\t')?;
            if !app(id) {
                return None;
            }
            Some((
                id.to_owned(),
                match old {
                    "-" => None,
                    "1" => Some(1),
                    _ => return None,
                },
            ))
        })
        .collect()
}

fn save(saved: &Saved) -> bool {
    let file = data_dir().join("native-banners.txt");
    if saved.is_empty() {
        return std::fs::remove_file(file).is_ok();
    }
    let text: String = saved.iter().map(|(id, old)| format!("{}\t{id}\n", if old.is_some() { "1" } else { "-" })).collect();
    smooth_core::store::write_atomic(&file, text.as_bytes()).is_ok()
}

// Open an existing key only. Compare again immediately before writing so a user
// override made in Settings wins over the journal.
fn change(id: &str, expected: Option<u32>, to: Option<u32>) -> bool {
    unsafe {
        let mut key = HKEY::default();
        let result = RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(path(id)), None, KEY_QUERY_VALUE | KEY_SET_VALUE, &mut key);
        if result != ERROR_SUCCESS {
            return result == ERROR_FILE_NOT_FOUND;
        }
        let mut value = 0u32;
        let mut size = 4;
        let name = w!("ShowBanner");
        let status = RegGetValueW(key, None, name, RRF_RT_REG_DWORD, None, Some(&mut value as *mut _ as _), Some(&mut size));
        let ok = if status != ERROR_SUCCESS && status != ERROR_FILE_NOT_FOUND {
            false
        } else if (status == ERROR_SUCCESS).then_some(value) != expected {
            true
        } else if let Some(v) = to {
            RegSetValueExW(key, name, None, REG_DWORD, Some(&v.to_le_bytes())).is_ok()
        } else {
            RegDeleteValueW(key, name).is_ok()
        };
        let _ = RegCloseKey(key);
        ok
    }
}

pub fn restore() {
    let Some(mut saved) = load() else { return };
    if saved.is_empty() {
        return;
    }
    saved.retain(|id, old| !change(id, Some(0), *old));
    save(&saved);
}

pub fn suppress() {
    let Some(mut saved) = load() else { return };
    let mut added = Vec::new();
    for id in reg_keys(HKEY_CURRENT_USER, ROOT) {
        if !app(&id) || saved.contains_key(&id) {
            continue;
        }
        let p = path(&id);
        let read = |name| reg_u32(HKEY_CURRENT_USER, &p, name);
        if read("Enabled") == Some(0) || read("ShowInActionCenter") == Some(0) || reg_bytes(HKEY_CURRENT_USER, &p, "LastNotificationAddedTime").is_none() {
            continue;
        }
        let old = read("ShowBanner");
        if old.is_some_and(|v| v != 1) {
            continue;
        }
        saved.insert(id.clone(), old);
        added.push((id, old));
    }
    if !added.is_empty() && save(&saved) {
        for (id, old) in added {
            change(&id, old, Some(0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserve_missing_and_explicit_values() {
        let saved = parse("-\tApp.One\n1\tApp.Two\n").unwrap();
        assert_eq!(saved["App.One"], None);
        assert_eq!(saved["App.Two"], Some(1));
        for bad in ["0\tApp", "-\tApp\\Other", "1\tWindows.SystemToast.SecurityAndMaintenance", "-\tMicrosoft.SecHealthUI_a!SecHealthUI", "garbage"] {
            assert!(parse(bad).is_none());
        }
    }
}
