//! Windows registry read helpers for Windsurf Editor 2026.

pub const APP_KEY: &str = "Software\\Windsurf\\Windsurf Editor 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Windsurf Editor 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Windsurf Editor 2026") },
        RegValue { name: "Version",     value: String::from("v3.8.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Windsurf Editor 2026") },
        RegValue { name: "Publisher",       value: String::from("Windsurf") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Windsurf Editor 2026\\uninstall.exe\"") },
    ]
}
