use std::{env, path::PathBuf};

#[path = "../../scripts/release-version.rs"]
mod release_version;

fn main() {
    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let version = release_version::release_version(&manifest_dir);
    println!("cargo:rustc-env=PECOFENCE_RELEASE_VERSION={version}");
}
