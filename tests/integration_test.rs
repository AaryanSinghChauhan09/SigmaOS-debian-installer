use std::fs;
use std::path::Path;

use sigmaos_debian_installer_lib::{
    parse_and_audit_preseed, plan_install, validate_safe_path, InstallerError, PartitionScheme,
};

#[test]
fn preseed_audit_accepts_pinned_suite_and_rejects_cleartext_passwords() {
    // Arrange
    let safe_preseed = "d-i mirror/suite string trixie\nd-i passwd/root-login boolean false\n";
    let unsafe_preseed = "d-i passwd/user-password password secret123\n";

    // Act
    let ok = parse_and_audit_preseed(safe_preseed).expect("safe preseed passes");
    let err =
        parse_and_audit_preseed(unsafe_preseed).expect_err("cleartext password must be rejected");

    // Assert
    assert_eq!(ok.len(), 2);
    assert!(matches!(err, InstallerError::InsecureCredential(_)));
}

#[test]
fn plan_install_dry_run_and_apply_write_preseed() {
    // Arrange
    let out = std::env::temp_dir().join("sigmaos_di_preseed.cfg");
    let _ = fs::remove_file(&out);

    // Act
    let (dry_plan, _) = plan_install(
        "/dev/vda",
        "trixie",
        PartitionScheme::CryptoLvm,
        true,
        Some(&out),
        true,
    )
    .expect("dry plan succeeds");
    let exists_dry = out.exists();
    let (apply_plan, rendered) = plan_install(
        "/dev/vda",
        "trixie",
        PartitionScheme::CryptoLvm,
        true,
        Some(&out),
        false,
    )
    .expect("apply succeeds");
    let exists_apply = out.exists();
    let _ = fs::remove_file(&out);

    // Assert
    assert!(dry_plan.dry_run);
    assert!(!exists_dry);
    assert!(!apply_plan.dry_run);
    assert!(exists_apply);
    assert!(rendered.contains("partman-auto/method string crypto"));
}

#[test]
fn rejects_floating_suites_invalid_disk_and_traversal() {
    // Arrange
    let bad_path = Path::new("../preseed.cfg");

    // Act
    let suite_err = plan_install(
        "/dev/vda",
        "stable",
        PartitionScheme::Regular,
        true,
        None,
        true,
    )
    .expect_err("floating suite must fail");
    let disk_err = plan_install("sda", "trixie", PartitionScheme::Regular, true, None, true)
        .expect_err("invalid disk must fail");
    let trav_err = validate_safe_path(bad_path).expect_err("traversal must fail");

    // Assert
    assert_eq!(suite_err, InstallerError::FloatingSuite("stable".into()));
    assert!(matches!(disk_err, InstallerError::Validation(_)));
    assert!(matches!(trav_err, InstallerError::UnsafePath(_)));
}
