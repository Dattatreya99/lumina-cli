/// Validate a command against a platform-aware blocklist.
/// Returns `Ok(())` if the command is safe, or `Err(message)` if blocked.
pub fn validate_command(cmd: &str) -> Result<(), String> {
    let lower = cmd.to_lowercase();

    // ─── Cross-platform dangerous patterns ───
    let universal_blocklist: &[&str] = &[
        ":(){ :|:&};:", // fork bomb (bash)
    ];

    // ─── Windows-specific ───
    #[cfg(target_os = "windows")]
    let platform_blocklist: &[&str] = &[
        "format c:",
        "format d:",
        "del /s /q c:\\",
        "rd /s /q c:\\",
        "rmdir /s /q c:\\",
        "reg delete hklm",
        "reg delete hkcu",
        "bcdedit /delete",
        "diskpart",
        "cipher /w:c",
        "%0|%0", // cmd fork bomb
    ];

    // ─── macOS / Linux ───
    #[cfg(not(target_os = "windows"))]
    let platform_blocklist: &[&str] = &[
        "rm -rf /",
        "rm -rf /*",
        "mkfs",
        "dd if=",
        "> /dev/sda",
        "> /dev/nvme",
        "chmod -r 000 /",
        "chown -r",
        "mv / ",
    ];

    for pattern in universal_blocklist.iter().chain(platform_blocklist.iter()) {
        if lower.contains(pattern) {
            return Err(format!(
                "⛔ BLOCKED: Dangerous pattern '{}' detected. Command will NOT run.",
                pattern
            ));
        }
    }

    Ok(())
}