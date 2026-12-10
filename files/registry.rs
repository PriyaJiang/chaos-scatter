//! Windows registry read helpers for Chaos Scatter.

pub const APP_KEY: &str = "Software\\Chaos\\Chaos Scatter";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Chaos Scatter";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Chaos Scatter") },
        RegValue { name: "Version",     value: String::from("v3.9.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Chaos Scatter") },
        RegValue { name: "Publisher",       value: String::from("Chaos") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Chaos Scatter\\uninstall.exe\"") },
    ]
}
