//! Windows registry read helpers for Ulysses 25.

pub const APP_KEY: &str = "Software\\Ulysses\\Ulysses 25";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ulysses 25";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ulysses 25") },
        RegValue { name: "Version",     value: String::from("v2.1.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ulysses 25") },
        RegValue { name: "Publisher",       value: String::from("Ulysses") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ulysses 25\\uninstall.exe\"") },
    ]
}
