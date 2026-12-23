//! Linker settings and resources for the Windows executable. No build tools are
//! needed.

#[path = "res.rs"]
mod res;

fn main() {
    println!("cargo:rerun-if-changed=res.rs");
    println!("cargo:rerun-if-changed=assets/qallap.ico");
    println!("cargo:rerun-if-changed=qallap.manifest");
    let var = |name| std::env::var(name).unwrap_or_default();
    if var("CARGO_CFG_TARGET_OS") != "windows" || var("CARGO_CFG_TARGET_ENV") != "msvc" {
        return;
    }
    let manifest = std::path::Path::new(&var("CARGO_MANIFEST_DIR")).join("qallap.manifest");
    println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
    println!(
        "cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}",
        manifest.display()
    );
    // The icon and the version details.
    let ico = std::fs::read("assets/qallap.ico").expect("assets/qallap.ico");
    let resources = res::resource_file(&ico, &var("CARGO_PKG_VERSION")).expect("resources");
    let path = std::path::Path::new(&var("OUT_DIR")).join("qallap.res");
    std::fs::write(&path, resources).expect("qallap.res");
    println!("cargo:rustc-link-arg-bins={}", path.display());
    // Libraries linked at load time also come from System32 only.
    println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
}
