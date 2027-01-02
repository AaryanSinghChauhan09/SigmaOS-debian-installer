# SigmaOS-debian-installer

SigmaOS preseed & unattended installation planner (d-i preseed validation, partitioning, LUKS/GRUB plan)

**Status:** Implemented · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `debian-installer`, `d-i`, `preseed`, `unattended-install`
- **Depends on:** `SigmaOS-preseed`, `SigmaOS-live-build`
- **Test evidence:** `cargo test --offline (3 AAA integration tests: preseed cleartext-password audit, dry-run/apply CryptoLvm install planning, floating-suite/disk/traversal guards)`
- **Next milestone:** Integrate directly into SigmaOS-ISO preseed.cfg validation gate

## Overview

SigmaOS preseed & unattended installation planner (`sigmaos-debian-installer`).

## Capabilities

- **Preseed Security & Suite Audit (`audit`):** Rejects cleartext `password` keys and floating suites (`stable`, `testing`) in `d-i` preseed files.
- **Unattended Install Planner (`plan`):** Validates block device paths, supports `regular`, `lvm`, and `crypto` (LUKS2) partitioning schemes for UEFI/BIOS targets, defaults to `--dry-run`, and supports `--apply` and `--json`.

## Verification

```sh
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
```

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Depends on

- [SigmaOS-preseed](https://github.com/AaryanSinghChauhan09/SigmaOS-preseed) — declared dependency
- [SigmaOS-live-build](https://github.com/AaryanSinghChauhan09/SigmaOS-live-build) — declared dependency

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-debian-installer)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
