#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! SigmaOS preseed & unattended installation planner (`SigmaOS-debian-installer`).
//!
//! Provides deterministic `d-i` preseed parsing and validation (rejecting
//! hardcoded/default cleartext passwords and floating suites), partitioning /
//! LUKS encryption / GRUB installation planning, and `--dry-run`/`--apply`
//! preseed synthesis.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path};

use thiserror::Error;

/// Errors returned by `SigmaOS-debian-installer`.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum InstallerError {
    /// Input path contains `..` traversal.
    #[error("unsafe path rejected: {0}")]
    UnsafePath(String),

    /// Floating suite name (e.g. `stable`, `testing`) is disallowed.
    #[error("floating suite '{0}' is disallowed; use a pinned suite")]
    FloatingSuite(String),

    /// Cleartext password or insecure default credential found in preseed.
    #[error("security violation: cleartext password or insecure secret in '{0}'")]
    InsecureCredential(String),

    /// Validation or syntax error.
    #[error("installer validation error: {0}")]
    Validation(String),

    /// I/O error.
    #[error("I/O error: {0}")]
    Io(String),
}

/// Floating suite names rejected for reproducible installations.
pub const FLOATING_SUITES: &[&str] = &["stable", "testing", "oldstable", "oldoldstable"];

/// Supported target partition layouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartitionScheme {
    /// Guided unencrypted single/atomic layout.
    Regular,
    /// Guided LVM layout.
    Lvm,
    /// Guided LUKS2 encrypted LVM layout.
    CryptoLvm,
}

impl PartitionScheme {
    /// Parse scheme token (`regular`, `lvm`, `crypto`).
    pub fn parse(raw: &str) -> Result<Self, InstallerError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "regular" => Ok(Self::Regular),
            "lvm" => Ok(Self::Lvm),
            "crypto" | "crypto-lvm" => Ok(Self::CryptoLvm),
            other => Err(InstallerError::Validation(format!(
                "unsupported partition scheme '{other}'"
            ))),
        }
    }

    /// Canonical preseed `partman-auto/method` value.
    pub fn partman_method(self) -> &'static str {
        match self {
            Self::Regular => "regular",
            Self::Lvm => "lvm",
            Self::CryptoLvm => "crypto",
        }
    }
}

/// Parsed preseed key-value answer record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreseedEntry {
    /// Owner component (e.g. `d-i`).
    pub owner: String,
    /// Question key (e.g. `mirror/suite`).
    pub key: String,
    /// Debconf type (`string`, `boolean`, `select`, `password`, etc.).
    pub value_type: String,
    /// Answer value.
    pub value: String,
}

/// Install plan specification and step sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallPlan {
    /// Target block device (e.g. `/dev/vda`).
    pub disk: String,
    /// Pinned target suite.
    pub suite: String,
    /// Partitioning scheme.
    pub scheme: PartitionScheme,
    /// Whether UEFI mode is enabled.
    pub uefi: bool,
    /// Ordered installer stages.
    pub stages: Vec<String>,
    /// Whether execution was skipped due to `--dry-run`.
    pub dry_run: bool,
}

/// Validate that a path contains no `..` parent traversal.
pub fn validate_safe_path(path: &Path) -> Result<(), InstallerError> {
    for comp in path.components() {
        if matches!(comp, Component::ParentDir) {
            return Err(InstallerError::UnsafePath(path.display().to_string()));
        }
    }
    Ok(())
}

/// Validate a pinned suite name, rejecting floating suites.
pub fn validate_suite(suite: &str) -> Result<(), InstallerError> {
    let trimmed = suite.trim();
    if trimmed.is_empty() {
        return Err(InstallerError::Validation("suite cannot be empty".into()));
    }
    if FLOATING_SUITES.contains(&trimmed) {
        return Err(InstallerError::FloatingSuite(trimmed.to_string()));
    }
    Ok(())
}

/// Validate target disk device path.
pub fn validate_disk_device(disk: &str) -> Result<(), InstallerError> {
    let trimmed = disk.trim();
    if !trimmed.starts_with("/dev/") || trimmed.contains("..") || trimmed.len() <= 5 {
        return Err(InstallerError::Validation(format!(
            "invalid block device '{trimmed}'"
        )));
    }
    Ok(())
}

/// Parse and security-audit a `d-i` preseed configuration string.
pub fn parse_and_audit_preseed(input: &str) -> Result<Vec<PreseedEntry>, InstallerError> {
    let mut entries = Vec::new();
    for (idx, raw) in input.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.splitn(4, char::is_whitespace);
        let owner = parts
            .next()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| InstallerError::Validation(format!("line {} missing owner", idx + 1)))?;
        let key = parts
            .next()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| InstallerError::Validation(format!("line {} missing key", idx + 1)))?;
        let value_type = parts
            .next()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| InstallerError::Validation(format!("line {} missing type", idx + 1)))?;
        let value = parts.next().unwrap_or("").trim().to_string();

        if key.contains("password") && !key.contains("password-crypted") && !value.is_empty() {
            return Err(InstallerError::InsecureCredential(key.to_string()));
        }
        if key == "mirror/suite" || key == "mirror/codename" {
            validate_suite(&value)?;
        }

        entries.push(PreseedEntry {
            owner: owner.to_string(),
            key: key.to_string(),
            value_type: value_type.to_string(),
            value,
        });
    }
    Ok(entries)
}

/// Render a secure, pinned `d-i` preseed configuration and optionally write it in `--apply` mode.
pub fn plan_install(
    disk: &str,
    suite: &str,
    scheme: PartitionScheme,
    uefi: bool,
    preseed_out: Option<&Path>,
    dry_run: bool,
) -> Result<(InstallPlan, String), InstallerError> {
    validate_disk_device(disk)?;
    validate_suite(suite)?;
    if let Some(p) = preseed_out {
        validate_safe_path(p)?;
    }

    let mut kv = BTreeMap::new();
    kv.insert("mirror/suite", suite.to_string());
    kv.insert("partman-auto/disk", disk.to_string());
    kv.insert("partman-auto/method", scheme.partman_method().to_string());
    kv.insert(
        "grub-installer/only_debian",
        if uefi { "true" } else { "false" }.to_string(),
    );

    let preseed = format!(
        "# SigmaOS unattended installer preseed\n\
         d-i mirror/suite string {suite}\n\
         d-i partman-auto/disk string {disk}\n\
         d-i partman-auto/method string {method}\n\
         d-i partman-auto/choose_recipe select atomic\n\
         d-i passwd/root-login boolean false\n\
         d-i grub-installer/only_debian boolean {only_deb}\n\
         d-i grub-installer/bootdev string {disk}\n",
        suite = kv["mirror/suite"],
        disk = kv["partman-auto/disk"],
        method = kv["partman-auto/method"],
        only_deb = kv["grub-installer/only_debian"]
    );

    if !dry_run {
        if let Some(p) = preseed_out {
            if let Some(parent) = p.parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent).map_err(|e| InstallerError::Io(e.to_string()))?;
                }
            }
            fs::write(p, &preseed).map_err(|e| InstallerError::Io(e.to_string()))?;
        }
    }

    let stages = vec![
        format!("validate target disk {disk}"),
        format!("partition disk using '{}' scheme", scheme.partman_method()),
        format!("debootstrap pinned suite '{suite}'"),
        format!(
            "install bootloader ({}) on {disk}",
            if uefi {
                "UEFI shim-signed + GRUB"
            } else {
                "BIOS GRUB"
            }
        ),
    ];

    Ok((
        InstallPlan {
            disk: disk.to_string(),
            suite: suite.to_string(),
            scheme,
            uefi,
            stages,
            dry_run,
        },
        preseed,
    ))
}
