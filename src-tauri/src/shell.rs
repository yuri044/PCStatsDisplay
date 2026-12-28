use serde::{Deserialize, Serialize};
use std::process::Command;
use std::os::windows::process::CommandExt;
use windows::Win32::Globalization::{MultiByteToWideChar, CP_OEMCP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS};


// CREATE_NO_WINDOW flag to prevent popping up a console window
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Serialize, Deserialize)]
pub struct CommandResult {
    pub stdout: String,
    pub stderr: String,
    pub success: bool,
    pub code: Option<i32>,
}

#[tauri::command]
pub async fn execute_shell_command(command: String) -> Result<CommandResult, String> {
    tracing::info!(command = %command, "Executing shell command");

    // We use powershell as the default shell for Windows
    let output = Command::new("powershell")
        .args(["-NoProfile", "-Command", &command])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Failed to spawn process: {}", e))?;

    let stdout = decode_console(&output.stdout);
    let stderr = decode_console(&output.stderr);

    Ok(CommandResult {
        stdout,
        stderr,
        success: output.status.success(),
        code: output.status.code(),
    })
}

/// Decode console output line by line: UTF-8 when valid, otherwise the
/// system OEM code page (CP932 on Japanese Windows).
fn decode_console(bytes: &[u8]) -> String {
    bytes
        .split_inclusive(|&b| b == b'\n')
        .map(|line| match std::str::from_utf8(line) {
            Ok(s) => s.to_owned(),
            Err(_) => decode_oem(line),
        })
        .collect()
}

fn decode_oem(bytes: &[u8]) -> String {
    let flags = MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0);
    // One input byte never yields more than one UTF-16 unit in an OEM code page
    let mut wide = vec![0u16; bytes.len()];
    let len = unsafe { MultiByteToWideChar(CP_OEMCP, flags, bytes, Some(&mut wide)) };
    if len <= 0 {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    String::from_utf16_lossy(&wide[..len as usize])
}
