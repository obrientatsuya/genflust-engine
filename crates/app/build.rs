//! Windows resource: embeds the owner-provided brand icon into engine.exe
//! (Explorer/taskbar icon). No-op on non-Windows targets.

fn main() {
    println!("cargo:rerun-if-changed=../../crates/editor-gpui/assets/brand/icone_ascii.ico");
    println!("cargo:rerun-if-changed=icon.rc");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("icon.rc", embed_resource::NONE)
            .manifest_optional()
            .expect("embed icon.rc into engine.exe");
    }
}
