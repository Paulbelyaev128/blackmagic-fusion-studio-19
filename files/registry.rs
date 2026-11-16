//! Windows registry read helpers for Blackmagic Fusion Studio 19.

pub const APP_KEY: &str = "Software\\Blackmagic\\Blackmagic Fusion Studio 19";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Blackmagic Fusion Studio 19";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Blackmagic Fusion Studio 19") },
        RegValue { name: "Version",     value: String::from("v3.7.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Blackmagic Fusion Studio 19") },
        RegValue { name: "Publisher",       value: String::from("Blackmagic") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Blackmagic Fusion Studio 19\\uninstall.exe\"") },
    ]
}
