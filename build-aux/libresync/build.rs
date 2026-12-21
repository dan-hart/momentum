// SPDX-License-Identifier: GPL-3.0-or-later
// Keep the verified source checkout pristine, including for Android source archives.
// Patch only the build's private copy, never a shared LibreSync checkout.
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    let source = PathBuf::from("../../libresync-src/crates/libresync/src");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let patch = PathBuf::from("network.patch").canonicalize().unwrap();
    println!("cargo:rerun-if-changed={}", source.display());
    println!("cargo:rerun-if-changed=network.patch");
    for entry in fs::read_dir(source).expect("prepare pinned LibreSync sources") {
        let entry = entry.unwrap();
        if entry.path().extension().is_some_and(|ext| ext == "rs") {
            fs::copy(entry.path(), out.join(entry.file_name())).unwrap();
        }
    }
    let status = Command::new("patch")
        .current_dir(out)
        .args(["-f", "-F", "0", "-p1", "-i"])
        .arg(patch)
        .status()
        .expect("patch is required to build the LibreSync networking backport");
    assert!(status.success(), "expected pristine LibreSync v0.6.0");
}
