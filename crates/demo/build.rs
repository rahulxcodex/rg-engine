//! Keep MinGW from exporting all Rust symbols from the demo DLL.
fn main() {
    // Only the WebAssembly host needs generated bindings. An empty export
    // list otherwise triggers MinGW auto-export and overflows PE ordinals.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu")
    {
        println!("cargo:rustc-cdylib-link-arg=-Wl,--exclude-all-symbols");
    }
}
