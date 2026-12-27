//! Reading and writing the nags' values, and being told when a key changes. Everything is under
//! HKCU\Software\Microsoft\Windows\CurrentVersion, so none of it needs admin rights.

use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{ERROR_SUCCESS, HANDLE};
use windows::Win32::System::Registry::*;

const CURRENT_VERSION: &str = r"Software\Microsoft\Windows\CurrentVersion";

pub struct Key(HKEY);

impl Drop for Key {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

fn path(key: &str) -> HSTRING {
    HSTRING::from(if key.is_empty() { CURRENT_VERSION.into() } else { format!(r"{CURRENT_VERSION}\{key}") })
}

fn open(key: &str, access: REG_SAM_FLAGS) -> Option<Key> {
    let mut h = HKEY::default();
    let r = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, &path(key), None, access, &mut h) };
    (r == ERROR_SUCCESS).then_some(Key(h))
}

pub fn key_exists(key: &str) -> bool {
    open(key, KEY_READ).is_some()
}

pub fn read(key: &str, name: &str) -> Option<u32> {
    let k = open(key, KEY_READ)?;
    let (mut value, mut len) = (0u32, 4u32);
    let r = unsafe { RegGetValueW(k.0, PCWSTR::null(), &HSTRING::from(name), RRF_RT_REG_DWORD, None, Some(&mut value as *mut _ as _), Some(&mut len)) };
    (r == ERROR_SUCCESS).then_some(value)
}

pub fn write(key: &str, name: &str, value: u32) -> Result<(), String> {
    let mut h = HKEY::default();
    let r = unsafe { RegCreateKeyExW(HKEY_CURRENT_USER, &path(key), None, w!(""), REG_OPTION_NON_VOLATILE, KEY_SET_VALUE, None, &mut h, None) };
    if r != ERROR_SUCCESS {
        return Err(format!("{key}: Windows said {}", r.0));
    }
    let k = Key(h);
    let r = unsafe { RegSetValueExW(k.0, &HSTRING::from(name), None, REG_DWORD, Some(&value.to_le_bytes())) };
    if r == ERROR_SUCCESS { Ok(()) } else { Err(format!(r"{key}\{name}: Windows said {}", r.0)) }
}

/// Take a value away again; and its key too, if it wasn't there and has nothing else in it.
pub fn remove(key: &str, name: &str, and_key: bool) -> Result<(), String> {
    if read(key, name).is_some() {
        let r = open(key, KEY_SET_VALUE).map(|k| unsafe { RegDeleteValueW(k.0, &HSTRING::from(name)) });
        if r != Some(ERROR_SUCCESS) {
            return Err(format!(r"{key}\{name}: Windows said {}", r.map_or(5, |r| r.0)));
        }
    }
    let empty = and_key
        && open(key, KEY_READ).is_some_and(|k| {
            let (mut keys, mut values) = (1u32, 1u32);
            let r = unsafe { RegQueryInfoKeyW(k.0, None, None, None, Some(&mut keys), None, None, Some(&mut values), None, None, None, None) };
            r == ERROR_SUCCESS && keys == 0 && values == 0
        });
    // RegDeleteKeyW refuses a key with others in it, so nothing else can go with this one.
    if empty {
        unsafe {
            let _ = RegDeleteKeyW(HKEY_CURRENT_USER, &path(key));
        }
    }
    Ok(())
}

/// A key held open so Windows signals `event`, once, when a value in it changes. A key that isn't
/// there is watched through its nearest parent, for when it appears.
pub fn watch(key: &str, event: HANDLE) -> Option<Key> {
    let mut at = key;
    let k = loop {
        if let Some(k) = open(at, KEY_NOTIFY) {
            break k;
        }
        if at.is_empty() {
            return None;
        }
        at = at.rfind('\\').map_or("", |i| &at[..i]);
    };
    let what = if at == key { REG_NOTIFY_CHANGE_LAST_SET | REG_NOTIFY_CHANGE_NAME } else { REG_NOTIFY_CHANGE_NAME };
    let r = unsafe { RegNotifyChangeKeyValue(k.0, false, what | REG_NOTIFY_THREAD_AGNOSTIC, Some(event), true) };
    (r == ERROR_SUCCESS).then_some(k)
}
