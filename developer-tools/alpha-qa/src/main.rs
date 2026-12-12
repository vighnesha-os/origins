//! `alpha-qa`: a thin command over the library. Run by the name `qemu-system-x86_64`, it is the
//! stand-in that the start file finds first in `PATH`; run by the name `id`, it is the made-up
//! `id` of B4. Otherwise it reads its options and does what they ask.

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args();
    let name = PathBuf::from(args.next().unwrap_or_default());
    let args: Vec<String> = args.collect();
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    match name.file_name().and_then(|n| n.to_str()) {
        Some(alpha_qa::shim::NAME) => return ExitCode::from(alpha_qa::shim::main(&name, &args)),
        Some("id") => return ExitCode::from(alpha_qa::shim::root_id(&args)),
        _ => {}
    }
    let _ = &name;
    let options = match alpha_qa::options::Options::parse(&args) {
        Ok(options) => options,
        Err(e) => {
            eprintln!("alpha-qa: {e}");
            eprintln!("{}", alpha_qa::options::USAGE);
            return ExitCode::from(2);
        }
    };
    match alpha_qa::run(&options, &mut std::io::stdout()) {
        Ok(status) => ExitCode::from(status),
        Err(e) => {
            eprintln!("alpha-qa: {e}");
            ExitCode::from(2)
        }
    }
}
