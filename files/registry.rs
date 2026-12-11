//! Windows registry read helpers for Visual Data Tools Datagraph.

pub const APP_KEY: &str = "Software\\Visual\\Visual Data Tools Datagraph";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Visual Data Tools Datagraph";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Visual Data Tools Datagraph") },
        RegValue { name: "Version",     value: String::from("v4.3.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Visual Data Tools Datagraph") },
        RegValue { name: "Publisher",       value: String::from("Visual") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Visual Data Tools Datagraph\\uninstall.exe\"") },
    ]
}
