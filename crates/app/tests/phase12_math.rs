//! ENG-12-05b: backend matemático registrado em snapshot/handshake e rejeição
//! de mistura de backends. Rodar default e com `--features math-q32`.

use app::Project;

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-p12math-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("engine.toml"), "name = \"math\"\n").unwrap();
    std::fs::write(
        dir.join("main.luau"),
        "--!strict\nfunction load()\n local e = ent.new(\"m\", 2, 3)\n ent.set(e, \"v\", 0)\nend\nfunction update(dt)\n local e = ent.each(\"m\")[1]\n if e then ent.set(e, \"v\", (ent.get(e, \"v\") or 0) + rnd(7)) end\nend\nfunction draw() gfx.clear(0) end\n",
    )
    .unwrap();
    dir
}

#[test]
fn snapshot_records_backend_and_rejects_mismatch() {
    let root = scratch("snap");
    let mut p = Project::build(&root, 42).unwrap();
    p.run_frames(3).unwrap();
    let snap = p.snapshot().unwrap();
    assert_eq!(snap.math_backend, core::math::BACKEND_ID);
    let mut bad = snap.clone();
    bad.math_backend = if core::math::BACKEND_ID == "q16_16" {
        "q32_32".into()
    } else {
        "q16_16".into()
    };
    let frame = p.clock.frame;
    let err = p.restore(&bad).unwrap_err();
    assert_eq!(err.code, "E047");
    assert_eq!(
        p.clock.frame, frame,
        "restore inválido não altera o projeto"
    );

    let mut q = Project::build(&root, 42).unwrap();
    q.restore(&snap).unwrap();
    let mut expected = Project::build(&root, 42).unwrap();
    expected.restore(&snap).unwrap();
    q.run_frames(5).unwrap();
    expected.run_frames(5).unwrap();
    assert_eq!(q.frame_hash, expected.frame_hash);
    assert_eq!(q.state_hash().unwrap(), expected.state_hash().unwrap());
    std::fs::remove_dir_all(&root).ok();
}

#[cfg(feature = "math-q32")]
#[test]
fn q32_backend_is_active_and_deterministic() {
    assert_eq!(core::math::BACKEND_ID, "q32_32");
    let root = scratch("q32");
    let mut a = Project::build(&root, 7).unwrap();
    a.run_frames(4).unwrap();
    let snap = a.snapshot().unwrap();
    assert_eq!(snap.math_backend, "q32_32");
    let mut b = Project::build(&root, 7).unwrap();
    b.restore(&snap).unwrap();
    a.restore(&snap).unwrap();
    a.run_frames(6).unwrap();
    b.run_frames(6).unwrap();
    assert_eq!(a.frame_hash, b.frame_hash);
    assert_eq!(a.state_hash().unwrap(), b.state_hash().unwrap());
    #[cfg(feature = "net")]
    assert_eq!(net::MathBackend::current(), net::MathBackend::Q32_32);
    std::fs::remove_dir_all(&root).ok();
}

#[cfg(not(feature = "math-q32"))]
#[test]
fn q16_backend_is_default() {
    assert_eq!(core::math::BACKEND_ID, "q16_16");
    #[cfg(feature = "net")]
    assert_eq!(net::MathBackend::current(), net::MathBackend::Q16_16);
}
