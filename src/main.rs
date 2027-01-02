#![cfg_attr(not(test), deny(unused_must_use))]
#![allow(clippy::too_many_arguments)]
#[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
compile_error!("Rollcase Metal Preview targets Apple silicon macOS.");
#[macro_use]
mod mac;
mod app;
mod archive;
mod art;
mod audio;
mod bitmap;
mod browser;
mod controls;
mod icons;
mod metal;
mod motion;
mod panels;
#[cfg(any(test, feature = "qa"))]
mod qa;
mod render;
mod ui;
fn main() -> std::process::ExitCode {
    let _pool = mac::Pool::new();
    let args = std::env::args().collect::<Vec<_>>();
    let result = match args.get(1).map(String::as_str) {
        #[cfg(not(any(test, feature = "qa")))]
        Some("--snapshot" | "--gpu-check") => {
            Err("Build with the qa feature to run render checks.".into())
        }
        #[cfg(any(test, feature = "qa"))]
        Some(mode @ ("--snapshot" | "--gpu-check")) => {
            let output = std::path::Path::new(".build").join(if mode == "--snapshot" {
                "reference"
            } else {
                "metal"
            });
            std::fs::create_dir_all(&output)
                .map_err(|e| e.to_string())
                .and_then(|_| qa::render(mode == "--gpu-check", &output))
        }
        _ => app::run(),
    };
    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests;
