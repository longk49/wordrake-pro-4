//! Windows registry read helpers for Wordrake Pro 4.

pub const APP_KEY: &str = "Software\\Wordrake\\Wordrake Pro 4";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Wordrake Pro 4";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Wordrake Pro 4") },
        RegValue { name: "Version",     value: String::from("v1.1.28") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Wordrake Pro 4") },
        RegValue { name: "Publisher",       value: String::from("Wordrake") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Wordrake Pro 4\\uninstall.exe\"") },
    ]
}
