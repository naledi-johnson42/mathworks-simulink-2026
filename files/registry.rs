//! Windows registry read helpers for Mathworks Simulink 2026.

pub const APP_KEY: &str = "Software\\Mathworks\\Mathworks Simulink 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mathworks Simulink 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mathworks Simulink 2026") },
        RegValue { name: "Version",     value: String::from("v4.0.1") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mathworks Simulink 2026") },
        RegValue { name: "Publisher",       value: String::from("Mathworks") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mathworks Simulink 2026\\uninstall.exe\"") },
    ]
}
