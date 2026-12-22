"""Read and validate the Cargo baseline and fork release version."""

import argparse
from pathlib import Path
import re
import tomllib


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tag", help="Require this Git tag to match the release version")
    args = parser.parse_args()

    manifest = Path(__file__).resolve().parents[1] / "Cargo.toml"
    with manifest.open("rb") as file:
        workspace = tomllib.load(file)["workspace"]
    cargo_version = workspace["package"]["version"]
    release_version = workspace["metadata"]["pecofence"]["release-version"]
    if not re.fullmatch(r"(?:0|[1-9][0-9]{0,4})(?:\.(?:0|[1-9][0-9]{0,4})){3}", release_version):
        parser.error("release-version must have four numeric components")
    *baseline, revision = release_version.split(".")
    if ".".join(baseline) != cargo_version:
        parser.error(f"release-version must start with the Cargo version {cargo_version}.")
    if any(int(part) > 65535 for part in (*baseline, revision)):
        parser.error("Windows version components must be at most 65535")
    if args.tag is not None and args.tag != f"v{release_version}":
        parser.error(f"tag must match v{release_version} from Cargo.toml")
    print(release_version)


if __name__ == "__main__":
    main()
