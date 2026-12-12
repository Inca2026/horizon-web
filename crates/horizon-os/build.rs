//! `cfg(horizon_browser)`: the browser's game, wasm built with atomics (web/build.sh). A wasm mod is
//! wasm without them, and for it horizon-os is std's own, as on native.
fn main() {
    println!("cargo:rustc-check-cfg=cfg(horizon_browser)");
    let wasm = std::env::var("CARGO_CFG_TARGET_ARCH").is_ok_and(|arch| arch == "wasm32");
    let atomics = std::env::var("CARGO_CFG_TARGET_FEATURE")
        .is_ok_and(|features| features.split(',').any(|feature| feature == "atomics"));
    if wasm && atomics {
        println!("cargo:rustc-cfg=horizon_browser");
    }
}
