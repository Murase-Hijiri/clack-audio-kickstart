use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    println!(
        "      {}[INFO]{} Building \"{{ plugin_name }}\"...",
        "\x1b[34m", "\x1b[0m"
    );

    let status = Command::new("cargo")
        .arg("build")
        .arg("-p")
        .arg("{{ project_name }}")
        .arg("--release")
        .status()?;

    if !status.success() {
        return Err("Build failed.".into());
    }

    let root_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("Project root directory not found.")
        .to_path_buf();

    let target_dir = root_dir.join("target").join("release");

    #[cfg(target_os = "windows")]
    let lib_name = "{{ project_name }}.dll";
    #[cfg(target_os = "macos")]
    let lib_name = "lib{{ project_name }}.dylib";
    #[cfg(target_os = "linux")]
    let lib_name = "lib{{ project_name }}.so";

    let source_path = target_dir.join(lib_name);

    if !source_path.exists() {
        return Err(format!("Output (\"{:?}\") not found.", source_path).into());
    }

    let home_dir = env::home_dir().ok_or("Could not get the home directory path.")?;

    let dest_dir = home_dir.join(".clap");
    let dest_path = dest_dir.join("{{ plugin_name }}.clap");

    if !dest_dir.exists() {
        println!(
            "      {}[INFO]{} Creating the destination directory: {:?}",
            "\x1b[34m", "\x1b[0m", dest_dir
        );
        fs::create_dir_all(&dest_dir)?;
    }

    println!(
        "      {}[INFO]{} The plugin is being copied...",
        "\x1b[34m", "\x1b[0m"
    );
    fs::copy(&source_path, &dest_path)?;

    println!(
        "      {}[INFO]{} Success! The plugin was copied to {:?}",
        "\x1b[34m", "\x1b[0m", dest_path
    );

    Ok(())
}
