//! Windows registry read helpers for Ease Us Partition Master Pro 19.

pub const APP_KEY: &str = "Software\\Ease\\Ease Us Partition Master Pro 19";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ease Us Partition Master Pro 19";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ease Us Partition Master Pro 19") },
        RegValue { name: "Version",     value: String::from("v2.0.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ease Us Partition Master Pro 19") },
        RegValue { name: "Publisher",       value: String::from("Ease") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ease Us Partition Master Pro 19\\uninstall.exe\"") },
    ]
}
