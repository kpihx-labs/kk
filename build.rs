use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=Cargo.lock");
    println!("cargo:rustc-check-cfg=cfg(kk_overrides)");
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let Ok(lock) = fs::read_to_string(manifest.join("Cargo.lock")) else {
        return;
    };
    // A local path override of openmls has no `source` field in Cargo.lock;
    // registry builds resolve the published openmls crate with its registry source.
    let local_overrides = lock
        .split("[[package]]")
        .any(|block| block.contains("name = \"openmls\"\n") && !block.contains("source = "));
    if local_overrides {
        println!("cargo:rustc-cfg=kk_overrides");
    }
}
