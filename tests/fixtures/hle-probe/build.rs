fn main() {
    // Delay loading is MSVC's linker feature (`/DELAYLOAD:`, `delayimp.lib`);
    // the GNU toolchain has none, and its ld reads `/DELAYLOAD:...` as a file
    // name and fails. The test that needs the delay-import table is skipped
    // off MSVC (`load_probe.rs`).
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-cdylib=/DELAYLOAD:victory-probe-delayed.dll");
        println!("cargo:rustc-link-lib=delayimp");
    }
}
