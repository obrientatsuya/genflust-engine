use std::path::PathBuf;

use pak::{Backing, EntryKind, Pak, PakBuilder};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-pak-{}-{name}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn sample() -> PakBuilder {
    let mut builder = PakBuilder::new();
    builder
        .add(EntryKind::Config, "engine.toml", b"name = \"p\"\n".to_vec())
        .unwrap();
    builder
        .add(EntryKind::Bytecode, "main.luau", vec![1, 2, 3, 4, 5])
        .unwrap();
    builder
        .add(EntryKind::Atlas, "atlas.bin", vec![9; 1024])
        .unwrap();
    builder
}

#[test]
fn writer_is_deterministic_and_roundtrips_lazily() {
    let mut reversed = PakBuilder::new();
    reversed
        .add(EntryKind::Atlas, "atlas.bin", vec![9; 1024])
        .unwrap();
    reversed
        .add(EntryKind::Bytecode, "main.luau", vec![1, 2, 3, 4, 5])
        .unwrap();
    reversed
        .add(EntryKind::Config, "engine.toml", b"name = \"p\"\n".to_vec())
        .unwrap();
    let a = sample().build().unwrap();
    let b = reversed.build().unwrap();
    assert_eq!(a, b, "entry insertion order must not affect pak bytes");

    let dir = scratch("roundtrip");
    let path = dir.join("game.pak");
    std::fs::write(&path, &a).unwrap();
    let pak = Pak::open(&path).unwrap();
    assert_eq!(pak.backing(), Backing::Mapped);
    assert_eq!(pak.entries().len(), 3);
    assert_eq!(pak.stats().cached_entries, 0);
    assert!(pak.loaded_names().is_empty());
    assert_eq!(&*pak.entry("main.luau").unwrap(), &[1, 2, 3, 4, 5]);
    assert_eq!(pak.loaded_names(), vec!["main.luau".to_string()]);
    assert_eq!(pak.stats().cached_entries, 1);
    // Cached read does not touch the payload again.
    let before = pak.stats();
    assert_eq!(&*pak.entry("main.luau").unwrap(), &[1, 2, 3, 4, 5]);
    assert_eq!(pak.stats(), before);
    // Lifecycle: unload then reload.
    assert!(pak.unload("main.luau"));
    assert_eq!(pak.stats().cached_entries, 0);
    assert_eq!(pak.entry("main.luau").unwrap().len(), 5);
    // Explicit loaded fallback behaves the same.
    let loaded = Pak::open_loaded(&path).unwrap();
    assert_eq!(loaded.backing(), Backing::Loaded);
    assert_eq!(loaded.info("atlas.bin").unwrap().kind, EntryKind::Atlas);
    assert_eq!(&*loaded.entry("atlas.bin").unwrap(), &vec![9u8; 1024]);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn corrupt_checksum_header_version_and_limits_are_rejected() {
    let mut builder = PakBuilder::new();
    builder
        .add(EntryKind::Bytecode, "main.luau", b"payload".to_vec())
        .unwrap();
    let mut bytes = builder.build().unwrap();
    // Flip payload byte -> entry checksum mismatch on first access.
    let last = bytes.len() - 1;
    let good = bytes.clone();
    let _ = &good;
    bytes[last] ^= 0xff;
    let pak = Pak::from_bytes(bytes).unwrap();
    let err = pak.entry("main.luau").unwrap_err();
    assert_eq!(err.code, "E174");
    assert!(err.msg.contains("checksum"));

    // Bad magic.
    let mut bytes = sample().build().unwrap();
    bytes[0] ^= 0xff;
    assert!(Pak::from_bytes(bytes).is_err());

    // Unsupported version.
    let mut bytes = sample().build().unwrap();
    bytes[8..12].copy_from_slice(&99u32.to_le_bytes());
    let err = Pak::from_bytes(bytes).unwrap_err();
    assert!(err.msg.contains("versão 99"));

    // Tampered index -> index checksum mismatch.
    let mut bytes = sample().build().unwrap();
    bytes[45] ^= 0xff;
    let err = Pak::from_bytes(bytes).unwrap_err();
    assert!(err.msg.contains("índice"));

    // Unsafe logical path is rejected by the builder.
    let mut builder = PakBuilder::new();
    let err = builder
        .add(EntryKind::Text, "../escape.txt", b"x".to_vec())
        .unwrap_err();
    assert_eq!(err.code, "E174");
    // Duplicate entry rejected.
    builder
        .add(EntryKind::Text, "ok.txt", b"x".to_vec())
        .unwrap();
    assert!(
        builder
            .add(EntryKind::Text, "ok.txt", b"y".to_vec())
            .is_err()
    );
}
