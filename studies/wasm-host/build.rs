use std::path::Path;

fn main() {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let out = std::env::var("OUT_DIR").unwrap();
    let guest_dir = Path::new(&manifest).join("guests");
    println!("cargo:rerun-if-changed={}", guest_dir.display());
    for entry in std::fs::read_dir(&guest_dir).unwrap().flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("wat") {
            continue;
        }
        let name = path.file_stem().unwrap().to_str().unwrap();
        let wat_src = std::fs::read_to_string(&path).unwrap();
        let wasm = wat::parse_str(&wat_src).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        std::fs::write(Path::new(&out).join(format!("{name}.wasm")), wasm).unwrap();
    }
}
