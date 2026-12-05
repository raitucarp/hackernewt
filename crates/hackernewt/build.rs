//! Embed the Windows icon and version info into the executable.

use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=assets/windows/hackernewt.rc.in");
    println!("cargo:rerun-if-changed=assets/windows/hackernewt.ico");
    let has_icon = Path::new("assets/windows/hackernewt.ico").exists();
    if !has_icon {
        println!("cargo:warning=no icon yet: run `cargo run -p make-icon`");
    }
    if has_icon && std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let rc = Path::new(&std::env::var("OUT_DIR").unwrap()).join("hackernewt.rc");
        std::fs::write(&rc, resource_script()).expect("write hackernewt.rc");
        embed_resource::compile(&rc, embed_resource::NONE).manifest_optional().expect("compile Windows resources");
    }
}

/// The resource template with the icon path and the crate version filled in.
fn resource_script() -> String {
    let icon = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/windows/hackernewt.ico");
    let version = env!("CARGO_PKG_VERSION");
    // Windows file versions are four numbers: "0.2.0-beta.1" becomes 0,2,0,0.
    let numeric = [env!("CARGO_PKG_VERSION_MAJOR"), env!("CARGO_PKG_VERSION_MINOR"), env!("CARGO_PKG_VERSION_PATCH"), "0"].join(",");
    include_str!("assets/windows/hackernewt.rc.in")
        .replace("@ICON@", &icon.display().to_string().replace('\\', "\\\\"))
        .replace("@NUMVERSION@", &numeric)
        .replace("@VERSION@", version)
}
