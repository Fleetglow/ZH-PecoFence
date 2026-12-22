// Cargo exposes workspace package fields to build scripts, but not workspace metadata.
// This reads the single quoted value in our manifest without adding a TOML dependency.
use std::{env, fs, path::Path};

pub fn release_version(manifest_dir: &Path) -> String {
    let manifest = manifest_dir.join("../../Cargo.toml");
    println!("cargo:rerun-if-changed={}", manifest.display());
    let text = fs::read_to_string(&manifest).expect("read workspace Cargo.toml");
    let version = text
        .lines()
        .map(str::trim)
        .skip_while(|line| *line != "[workspace.metadata.pecofence]")
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split_once('='))
        .find(|(key, _)| key.trim() == "release-version")
        .and_then(|(_, value)| value.trim().strip_prefix('"')?.split_once('"'))
        .map(|(version, _)| version)
        .expect("set workspace.metadata.pecofence.release-version in Cargo.toml");
    let cargo_version = env::var("CARGO_PKG_VERSION").expect("Cargo package version");
    assert!(
        version.split('.').count() == 4
            && version
                .rsplit_once('.')
                .is_some_and(|(base, _)| base == cargo_version)
            && version
                .split('.')
                .all(|part| part.parse::<u16>().is_ok_and(|n| n.to_string() == part)),
        "release-version must have four Windows version numbers and start with {cargo_version}."
    );
    version.to_owned()
}
