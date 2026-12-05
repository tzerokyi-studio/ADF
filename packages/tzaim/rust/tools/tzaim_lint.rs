use std::{env, path::Path, process};

fn main() {
    let mut args = env::args().skip(1);
    let mut app = None;
    let mut catalogue = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--app" => app = args.next(),
            "--catalog" => catalogue = args.next(),
            "--help" | "-h" => {
                println!(
                    "Usage: tzaim-lint --app <native-rust-source-dir> --catalog <typed-i18n-rs>"
                );
                return;
            }
            _ => {
                eprintln!("unknown option: {arg}");
                process::exit(2);
            }
        }
    }
    let (Some(app), Some(catalogue)) = (app, catalogue) else {
        eprintln!("expected --app and --catalog; use --help");
        process::exit(2);
    };
    match tzaim_ui::contract_gate::audit_app(Path::new(&app), Path::new(&catalogue)) {
        Ok(found) if found.is_empty() => {
            println!(
                "TZAIM_CONTRACT_PASS app={app} catalog={catalogue} (scoped lexical checks only)"
            )
        }
        Ok(findings) => {
            for f in &findings {
                eprintln!("{}:{}: [{}] {}", f.file.display(), f.line, f.rule, f.detail);
            }
            eprintln!("TZAIM_CONTRACT_FAIL violations={}", findings.len());
            process::exit(1);
        }
        Err(error) => {
            eprintln!("TZAIM_CONTRACT_FAIL: {error}");
            process::exit(2);
        }
    }
}
