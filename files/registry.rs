//! Windows registry read helpers for Pulsar Smasher.

pub const APP_KEY: &str = "Software\\Pulsar\\Pulsar Smasher";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pulsar Smasher";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pulsar Smasher") },
        RegValue { name: "Version",     value: String::from("v4.6.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pulsar Smasher") },
        RegValue { name: "Publisher",       value: String::from("Pulsar") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pulsar Smasher\\uninstall.exe\"") },
    ]
}
