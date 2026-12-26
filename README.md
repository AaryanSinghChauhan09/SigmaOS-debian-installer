# SigmaOS-debian-installer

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
