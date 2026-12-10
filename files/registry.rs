//! Windows registry read helpers for Flux Pure Compressor.

pub const APP_KEY: &str = "Software\\Flux\\Flux Pure Compressor";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Flux Pure Compressor";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Flux Pure Compressor") },
        RegValue { name: "Version",     value: String::from("v3.3.17") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Flux Pure Compressor") },
        RegValue { name: "Publisher",       value: String::from("Flux") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Flux Pure Compressor\\uninstall.exe\"") },
    ]
}
