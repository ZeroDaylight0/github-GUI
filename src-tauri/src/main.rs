// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let mut args = std::env::args().skip(1);
    // Git runs Grafit as its credential helper: answer and exit before any window starts.
    if args.next().as_deref() == Some(grafit_lib::CREDENTIAL_HELPER_ARG) {
        std::process::exit(grafit_lib::credential_helper(args.next().as_deref()));
    }
    grafit_lib::run()
}
