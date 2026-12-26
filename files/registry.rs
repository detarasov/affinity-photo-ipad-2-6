//! Windows registry read helpers for Affinity Photo Ipad 2 6.

pub const APP_KEY: &str = "Software\\Affinity\\Affinity Photo Ipad 2 6";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Affinity Photo Ipad 2 6";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Affinity Photo Ipad 2 6") },
        RegValue { name: "Version",     value: String::from("v2.8.28") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Affinity Photo Ipad 2 6") },
        RegValue { name: "Publisher",       value: String::from("Affinity") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Affinity Photo Ipad 2 6\\uninstall.exe\"") },
    ]
}
