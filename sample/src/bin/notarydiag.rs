// Main app executable, like NoteCraft's Contents/MacOS/notecraft.
// It runs the helper next to it, the way NoteCraft runs its bundled CLI.
use std::env;
use std::process::Command;

fn main() {
    println!("NotaryDiag {}", env!("CARGO_PKG_VERSION"));
    let exe = env::current_exe().expect("current exe");
    let helper = exe.with_file_name("notarydiag-helper");
    match Command::new(&helper).status() {
        Ok(status) => println!("helper exited with {status}"),
        Err(err) => println!("helper not started ({}): {err}", helper.display()),
    }
}
