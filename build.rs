use std::path::{Path, PathBuf};

/// Retrieve the Cargo project directory from the environment.
fn get_project_directory() -> PathBuf {
    PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set"))
}

/// Instruct Cargo to rerun this build script if the given path changes.
fn rerun_if_changed<P: AsRef<Path>>(path: P) {
    println!("cargo:rerun-if-changed={}", path.as_ref().display());
}

fn main() {
    let project_dir = get_project_directory();
    let template_dir = project_dir.join("templates");

    rerun_if_changed(&template_dir);

    assert!(template_dir.exists(), "target dir exists");
    assert!(template_dir.is_dir(), "target dir is directory");
}
