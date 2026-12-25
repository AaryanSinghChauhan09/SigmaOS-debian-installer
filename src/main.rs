#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! SigmaOS preseed & unattended installation planner CLI (`sigmaos-debian-installer`).

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_debian_installer_lib::{
    parse_and_audit_preseed, plan_install, validate_safe_path, InstallerError, PartitionScheme,
};

fn print_usage() {
    println!(
        "sigmaos-debian-installer — SigmaOS preseed & unattended install planner\n\
         \n\
         USAGE:\n\
         \tsigmaos-debian-installer [--json] [--dry-run|--apply] <COMMAND> [OPTIONS]\n\
         \n\
         COMMANDS:\n\
         \taudit --preseed <path>\n\
         \tplan --disk </dev/vda> [--suite <trixie>] [--scheme <regular|lvm|crypto>] [--bios] [--out <path>]\n\
         \t--help"
    );
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    let mut i = 0;
    while i + 1 < args.len() {
        if args[i] == flag {
            return Some(args[i + 1].clone());
        }
        i += 1;
    }
    None
}

fn run(args: &[String]) -> Result<String, InstallerError> {
    let mut json_mode = false;
    let mut dry_run = true;
    let mut uefi = true;
    let mut pos: Vec<String> = Vec::new();

    for a in args {
        match a.as_str() {
            "--json" => json_mode = true,
            "--dry-run" => dry_run = true,
            "--apply" => dry_run = false,
            "--bios" => uefi = false,
            "-h" | "--help" => {
                print_usage();
                return Ok(String::new());
            }
            _ => pos.push(a.clone()),
        }
    }

    if pos.is_empty() {
        print_usage();
        return Ok(String::new());
    }

    let cmd = pos[0].as_str();
    let rest = &pos[1..];

    match cmd {
        "audit" => {
            let p_str = flag_value(rest, "--preseed")
                .ok_or_else(|| InstallerError::Validation("missing --preseed".into()))?;
            let p = PathBuf::from(p_str);
            validate_safe_path(&p)?;
            let raw = fs::read_to_string(&p).map_err(|e| InstallerError::Io(e.to_string()))?;
            let entries = parse_and_audit_preseed(&raw)?;
            if json_mode {
                Ok(format!(
                    "{{\"status\":\"ok\",\"entries\":{}}}",
                    entries.len()
                ))
            } else {
                Ok(format!("preseed audit passed ({} entries)", entries.len()))
            }
        }
        "plan" => {
            let disk = flag_value(rest, "--disk")
                .ok_or_else(|| InstallerError::Validation("missing --disk".into()))?;
            let suite = flag_value(rest, "--suite").unwrap_or_else(|| "trixie".into());
            let scheme = PartitionScheme::parse(
                &flag_value(rest, "--scheme").unwrap_or_else(|| "crypto".into()),
            )?;
            let out = flag_value(rest, "--out").map(PathBuf::from);
            let (plan, _) = plan_install(&disk, &suite, scheme, uefi, out.as_deref(), dry_run)?;
            if json_mode {
                Ok(format!(
                    "{{\"status\":\"ok\",\"disk\":\"{}\",\"suite\":\"{}\",\"scheme\":\"{}\",\"uefi\":{},\"dry_run\":{},\"stages\":{}}}",
                    json_escape(&plan.disk),
                    json_escape(&plan.suite),
                    plan.scheme.partman_method(),
                    plan.uefi,
                    plan.dry_run,
                    plan.stages.len()
                ))
            } else {
                Ok(format!(
                    "install plan: {} ({}, {}, uefi={}, dry_run={})\n{}",
                    plan.disk,
                    plan.suite,
                    plan.scheme.partman_method(),
                    plan.uefi,
                    plan.dry_run,
                    plan.stages.join("\n")
                ))
            }
        }
        other => Err(InstallerError::Validation(format!(
            "unknown subcommand '{other}'"
        ))),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(out) => {
            if !out.is_empty() {
                println!("{out}");
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
