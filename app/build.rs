fn main() {
    // Release builds embed the public key updates are verified with.
    println!("cargo:rerun-if-changed=updater.pub");
    println!("cargo:rerun-if-env-changed=ZACK_UPDATE_PUBKEY");
    let key = std::env::var("ZACK_UPDATE_PUBKEY").ok().filter(|k| !k.trim().is_empty());
    let key = key.unwrap_or_else(|| std::fs::read_to_string("updater.pub").unwrap_or_default());
    println!("cargo:rustc-env=ZACK_UPDATE_PUBKEY={}", key.trim());
    tauri_build::build()
}
