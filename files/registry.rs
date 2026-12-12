//! Windows registry read helpers for Dmg Audio Limitless.

pub const APP_KEY: &str = "Software\\Dmg\\Dmg Audio Limitless";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dmg Audio Limitless";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dmg Audio Limitless") },
        RegValue { name: "Version",     value: String::from("v4.1.8") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dmg Audio Limitless") },
        RegValue { name: "Publisher",       value: String::from("Dmg") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dmg Audio Limitless\\uninstall.exe\"") },
    ]
}
