//! Windows registry read helpers for Soundtoys 5.

pub const APP_KEY: &str = "Software\\Soundtoys\\Soundtoys 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Soundtoys 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Soundtoys 5") },
        RegValue { name: "Version",     value: String::from("v2.4.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Soundtoys 5") },
        RegValue { name: "Publisher",       value: String::from("Soundtoys") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Soundtoys 5\\uninstall.exe\"") },
    ]
}
