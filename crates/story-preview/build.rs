//! The exe's icon and version info are the engine's, as the game's:
//! `cargo shuyi export windows --edition story-preview` links them in from
//! `shuyi.ron`'s `app` part (engine#3049).
//!
//! On the web (ticket 0767) the link leaves the web shell's JS functions
//! as imports, as the game's does (`crates/app/build.rs` says why it is
//! set here and not in `.cargo/config.toml`).

fn main() {
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        println!("cargo:rustc-link-arg=--allow-undefined");
    }
}
