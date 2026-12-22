//! Windows registry read helpers for Universal Audio Ssl G Bus Compressor.

pub const APP_KEY: &str = "Software\\Universal\\Universal Audio Ssl G Bus Compressor";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Universal Audio Ssl G Bus Compressor";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Universal Audio Ssl G Bus Compressor") },
        RegValue { name: "Version",     value: String::from("v4.3.1") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Universal Audio Ssl G Bus Compressor") },
        RegValue { name: "Publisher",       value: String::from("Universal") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Universal Audio Ssl G Bus Compressor\\uninstall.exe\"") },
    ]
}
