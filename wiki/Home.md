# SigmaOS-debian-installer Wiki

`SigmaOS-debian-installer` is the SigmaOS preseed & unattended installation planner (`sigmaos-debian-installer`).

## Implemented Features

- `audit`: Audits `d-i` preseed files, rejecting cleartext passwords and floating suites.
- `plan`: Synthesizes pinned `d-i` preseed configurations for `regular`, `lvm`, and `crypto` partitioning schemes (`--dry-run` default, `--apply`, `--json`).

## Verification

- `cargo fmt --check`
- `cargo clippy --offline --all-targets -- -D warnings`
- `cargo test --offline` (`3/3` AAA integration tests passing)
