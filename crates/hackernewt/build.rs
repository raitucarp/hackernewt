//! Embed the Windows icon and version info into the executable.

fn main() {
    println!("cargo:rerun-if-changed=assets/windows/hackernewt.rc");
    println!("cargo:rerun-if-changed=assets/windows/hackernewt.ico");
    let has_icon = std::path::Path::new("assets/windows/hackernewt.ico").exists();
    if !has_icon {
        println!("cargo:warning=no icon yet: run `cargo run -p hackernewt --example make_icon`");
    }
    if has_icon && std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("assets/windows/hackernewt.rc", embed_resource::NONE).manifest_optional().expect("compile Windows resources");
    }
}
