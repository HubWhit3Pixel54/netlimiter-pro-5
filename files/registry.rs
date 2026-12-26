//! Windows registry read helpers for Netlimiter Pro 5.

pub const APP_KEY: &str = "Software\\Netlimiter\\Netlimiter Pro 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Netlimiter Pro 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Netlimiter Pro 5") },
        RegValue { name: "Version",     value: String::from("v1.5.25") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Netlimiter Pro 5") },
        RegValue { name: "Publisher",       value: String::from("Netlimiter") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Netlimiter Pro 5\\uninstall.exe\"") },
    ]
}
