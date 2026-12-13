//! Windows registry read helpers for Impact Soundworks Pacific Ethereal.

pub const APP_KEY: &str = "Software\\Impact\\Impact Soundworks Pacific Ethereal";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Impact Soundworks Pacific Ethereal";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Impact Soundworks Pacific Ethereal") },
        RegValue { name: "Version",     value: String::from("v4.0.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Impact Soundworks Pacific Ethereal") },
        RegValue { name: "Publisher",       value: String::from("Impact") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Impact Soundworks Pacific Ethereal\\uninstall.exe\"") },
    ]
}
