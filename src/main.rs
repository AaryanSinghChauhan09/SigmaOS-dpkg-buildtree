#![forbid(unsafe_code)]

//! dpkg-buildtree CLI — drop-in compatible with the reference tool.

use sigmaos_dpkg_buildtree as bt;
use std::process::ExitCode;

fn main() -> ExitCode {
    let prog = std::env::args()
        .next()
        .and_then(|a| {
            std::path::Path::new(&a)
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| bt::PROG.to_string());
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut out = std::io::stdout().lock();
    let mut err = std::io::stderr().lock();
    ExitCode::from(bt::execute(&args, &prog, &mut out, &mut err) as u8)
}
