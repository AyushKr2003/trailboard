// How the binary is linked, on each system.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let root = std::env::var("CARGO_MANIFEST_DIR").expect("set by cargo");
        let manifest = format!("{root}/../../packaging/windows/trailboard.manifest");
        println!("cargo:rerun-if-changed={manifest}");
        // Without a manifest that names Windows 10, Windows tells Chromium it
        // is an older version, and its GPU process doesn't start.
        println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg-bins=/MANIFESTINPUT:{manifest}");
        // Chromium's main thread needs the 8 MB stack Linux gives; Windows gives 1.
        println!("cargo:rustc-link-arg-bins=/STACK:8388608");
        return;
    }
    // Let the binary find `libcef.so` in its own folder (the layout the Arch
    // package installs). The developer rpath to `CEF_PATH` comes from the
    // local `.cargo/config.toml`, and is searched after this one.
    println!("cargo:rustc-link-arg-bins=-Wl,-rpath,$ORIGIN");
}
