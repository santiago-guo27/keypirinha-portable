//! Windows registry read helpers for Keypirinha Portable.

pub const APP_KEY: &str = "Software\\Keypirinha\\Keypirinha Portable";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Keypirinha Portable";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Keypirinha Portable") },
        RegValue { name: "Version",     value: String::from("v3.0.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Keypirinha Portable") },
        RegValue { name: "Publisher",       value: String::from("Keypirinha") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Keypirinha Portable\\uninstall.exe\"") },
    ]
}
