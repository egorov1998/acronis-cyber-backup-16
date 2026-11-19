//! Windows registry read helpers for Acronis Cyber Backup 16.

pub const APP_KEY: &str = "Software\\Acronis\\Acronis Cyber Backup 16";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Acronis Cyber Backup 16";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Acronis Cyber Backup 16") },
        RegValue { name: "Version",     value: String::from("v2.5.18") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Acronis Cyber Backup 16") },
        RegValue { name: "Publisher",       value: String::from("Acronis") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Acronis Cyber Backup 16\\uninstall.exe\"") },
    ]
}
