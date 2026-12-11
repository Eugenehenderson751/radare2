//! Windows registry read helpers for Radare2.

pub const APP_KEY: &str = "Software\\Radare2\\Radare2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Radare2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Radare2") },
        RegValue { name: "Version",     value: String::from("v2.5.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Radare2") },
        RegValue { name: "Publisher",       value: String::from("Radare2") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Radare2\\uninstall.exe\"") },
    ]
}
