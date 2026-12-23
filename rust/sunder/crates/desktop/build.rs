//! Builds the app icon (assets/icon.ico) into Sunder.exe; see icon_resource.rs.
include!("icon_resource.rs");

fn main() {
    let dir = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    embed_app_icon(&dir.join("assets").join("icon.ico"));
}
