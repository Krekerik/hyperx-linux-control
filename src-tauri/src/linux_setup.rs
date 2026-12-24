use serde::Serialize;
use std::fs;
use std::path::Path;
use std::process::Command;

pub const UDEV_RULES_PATH: &str = "/etc/udev/rules.d/99-hyperx-control.rules";
pub const UDEV_SYSTEM_RULES_PATH: &str = "/usr/lib/udev/rules.d/99-hyperx-control.rules";
pub const QUIRKS_SYSFS_PATH: &str = "/sys/module/usbcore/parameters/quirks";

pub const UDEV_RULES_CONTENT: &str = r#"# HyperX Control — udev rules for HyperX wireless headsets
# HP, Inc. (0x03F0)
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="03f0", ATTRS{idProduct}=="06be", TAG+="uaccess", MODE="0660"
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="03f0", ATTRS{idProduct}=="02cc", TAG+="uaccess", MODE="0660"
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="03f0", ATTRS{idProduct}=="05b7", TAG+="uaccess", MODE="0660"
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="03f0", ATTRS{idProduct}=="0c9d", TAG+="uaccess", MODE="0660"
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="03f0", ATTRS{idProduct}=="098d", TAG+="uaccess", MODE="0660"
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="03f0", ATTRS{idProduct}=="1743", TAG+="uaccess", MODE="0660"
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="03f0", ATTRS{idProduct}=="1765", TAG+="uaccess", MODE="0660"
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="03f0", ATTRS{idProduct}=="08be", TAG+="uaccess", MODE="0660"
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="03f0", ATTRS{idProduct}=="018b", TAG+="uaccess", MODE="0660"
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="03f0", ATTRS{idProduct}=="0696", TAG+="uaccess", MODE="0660"
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="03f0", ATTRS{idProduct}=="0d93", TAG+="uaccess", MODE="0660"
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="03f0", ATTRS{idProduct}=="069f", TAG+="uaccess", MODE="0660"
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="03f0", ATTRS{idProduct}=="0995", TAG+="uaccess", MODE="0660"
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="03f0", ATTRS{idProduct}=="0e90", TAG+="uaccess", MODE="0660"
# Kingston / HyperX (0x0951)
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="0951", ATTRS{idProduct}=="1718", TAG+="uaccess", MODE="0660"
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="0951", ATTRS{idProduct}=="16c4", TAG+="uaccess", MODE="0660"
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="0951", ATTRS{idProduct}=="1723", TAG+="uaccess", MODE="0660"
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="0951", ATTRS{idProduct}=="1749", TAG+="uaccess", MODE="0660"
"#;

#[derive(Debug, Clone, Serialize)]
pub struct LinuxDiagnostics {
    pub kernel_version: String,
    pub kernel_supports_cloud3s_quirk: bool,
    pub udev_rules_installed: bool,
    pub active_quirks: String,
    pub cloud3s_quirk_active: bool,
    pub recommended_quirk_token: String,
    pub udev_install_command: String,
    pub runtime_quirk_command: String,
    pub permanent_kernel_param: String,
}

pub fn kernel_supports_quirk_str(release: &str) -> bool {
    let mut parts = release.trim().split(|c: char| !c.is_ascii_digit());
    let major: u32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor: u32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    major > 7 || (major == 7 && minor >= 2)
}

pub fn quirk_token_for_pid(pid: Option<u16>) -> String {
    match pid {
        Some(0x06BE) => "03f0:06be:r".to_string(),
        _ => "03f0:02cc:r".to_string(),
    }
}

pub fn is_quirk_present(active_quirks: &str, token: &str) -> bool {
    let prefix = token.split(':').take(2).collect::<Vec<_>>().join(":");
    active_quirks.split(',').any(|entry| {
        let e = entry.trim().to_ascii_lowercase();
        let p = prefix.to_ascii_lowercase();
        e.starts_with(&p) && e.rsplit(':').next().map(|f| f.contains('r')).unwrap_or(false)
    })
}

pub fn get_diagnostics(active_pid: Option<u16>) -> LinuxDiagnostics {
    let kernel_version = fs::read_to_string("/proc/sys/kernel/osrelease")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "unknown".to_string());
    let kernel_supports_cloud3s_quirk = kernel_supports_quirk_str(&kernel_version);

    let udev_rules_installed = Path::new(UDEV_RULES_PATH).exists()
        || Path::new(UDEV_SYSTEM_RULES_PATH).exists()
        || Path::new("/etc/udev/rules.d/99-hyperx-cloud3s.rules").exists();

    let active_quirks = fs::read_to_string(QUIRKS_SYSFS_PATH)
        .map(|s| s.trim().to_string())
        .unwrap_or_default();

    let recommended_quirk_token = quirk_token_for_pid(active_pid);
    let cloud3s_quirk_active = is_quirk_present(&active_quirks, &recommended_quirk_token)
        || is_quirk_present(&active_quirks, "03f0:02cc:r")
        || is_quirk_present(&active_quirks, "03f0:06be:r");

    let udev_install_command = format!(
        "sudo tee {UDEV_RULES_PATH} <<'EOF'\n{UDEV_RULES_CONTENT}EOF\nsudo udevadm control --reload-rules && sudo udevadm trigger"
    );
    let runtime_quirk_command = format!(
        "echo {recommended_quirk_token} | sudo tee {QUIRKS_SYSFS_PATH}"
    );
    let permanent_kernel_param = format!("usbcore.quirks={recommended_quirk_token}");

    LinuxDiagnostics {
        kernel_version,
        kernel_supports_cloud3s_quirk,
        udev_rules_installed,
        active_quirks,
        cloud3s_quirk_active,
        recommended_quirk_token,
        udev_install_command,
        runtime_quirk_command,
        permanent_kernel_param,
    }
}

pub fn run_pkexec_install_udev() -> Result<String, String> {
    let tmp_path = "/tmp/99-hyperx-control.rules";
    fs::write(tmp_path, UDEV_RULES_CONTENT).map_err(|e| format!("Failed to stage rules: {e}"))?;
    let script = format!(
        "cp '{tmp_path}' '{UDEV_RULES_PATH}' && chmod 644 '{UDEV_RULES_PATH}' && udevadm control --reload-rules && udevadm trigger"
    );
    let status = Command::new("pkexec")
        .arg("sh")
        .arg("-c")
        .arg(&script)
        .status()
        .map_err(|e| format!("pkexec failed to launch: {e}"))?;
    let _ = fs::remove_file(tmp_path);
    if status.success() {
        Ok("udev rules installed. Unplug and replug your USB dongle if it was already open.".to_string())
    } else {
        Err("udev installation cancelled or failed.".to_string())
    }
}

pub fn run_pkexec_apply_runtime_quirk(pid: Option<u16>) -> Result<String, String> {
    let token = quirk_token_for_pid(pid);
    let existing = fs::read_to_string(QUIRKS_SYSFS_PATH)
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let new_val = if is_quirk_present(&existing, &token) {
        existing
    } else if existing.is_empty() {
        token.clone()
    } else {
        format!("{existing},{token}")
    };
    let script = format!("printf '%s\\n' '{new_val}' > '{QUIRKS_SYSFS_PATH}'");
    let status = Command::new("pkexec")
        .arg("sh")
        .arg("-c")
        .arg(&script)
        .status()
        .map_err(|e| format!("pkexec failed to launch: {e}"))?;
    if status.success() {
        Ok(format!(
            "Applied runtime quirk {token}. Now unplug the dongle for 5 seconds and plug it back in!"
        ))
    } else {
        Err("Applying runtime quirk cancelled or failed.".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_kernel_version_for_quirk_support() {
        assert!(!kernel_supports_quirk_str("6.12.5-arch1-1"));
        assert!(!kernel_supports_quirk_str("7.1.0-cachyos"));
        assert!(kernel_supports_quirk_str("7.2.0-arch1-1"));
        assert!(kernel_supports_quirk_str("7.3.8-1-cachyos"));
    }

    #[test]
    fn detects_quirk_token_in_sysfs_string() {
        assert!(!is_quirk_present("", "03f0:02cc:r"));
        assert!(!is_quirk_present("1234:5678:k", "03f0:02cc:r"));
        assert!(is_quirk_present("03f0:02cc:r", "03f0:02cc:r"));
        assert!(is_quirk_present("1234:5678:k,03f0:02cc:rk", "03f0:02cc:r"));
    }
}
