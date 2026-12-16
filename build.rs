use clap_complete::{Generator, Shell};
use std::fs::{self, File};
use std::path::PathBuf;

#[allow(dead_code)]
#[path = "src/cli.rs"]
mod cli;

fn main() {
    // OUT_DIR is set by Cargo and is where all generated files should go:
    // https://doc.rust-lang.org/cargo/reference/build-scripts.html#outputs-of-the-build-script
    // https://doc.rust-lang.org/cargo/reference/environment-variables.html#environment-variables-cargo-sets-for-build-scripts
    let out_dir = std::env::var_os("OUT_DIR").unwrap();
    let mut completions_dir = PathBuf::from(&out_dir);
    completions_dir.push("completions");

    fs::create_dir_all(&completions_dir).unwrap();

    for shell in [
        Shell::Bash,
        Shell::Elvish,
        Shell::Fish,
        Shell::PowerShell,
        Shell::Zsh,
    ] {
        let path = completions_dir.join(shell.file_name(&cli::binary_name()));
        cli::write_completions(shell, &mut File::create(path).unwrap());
    }
}
