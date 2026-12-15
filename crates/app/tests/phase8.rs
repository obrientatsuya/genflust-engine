//! Fase 8 integrada: VFX TOML no runtime/check, Live View completo (métricas,
//! timeline, painéis/temas/plugins, som, pacote), scrub/playtest e `engine record`.
mod common;

use std::path::Path;
use std::process::Command;

use app::{Project, Scrubber};
use common::{engine, run_engine, scratch};

fn write(dir: &Path, rel: &str, body: &str) {
    let path = dir.join(rel);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, body).unwrap();
}

fn output(out: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn basic_project(name: &str, features: &str) -> std::path::PathBuf {
    let dir = scratch(name);
    write(
        &dir,
        "engine.toml",
        &format!("name = \"p8\"\nfeatures = [{features}]\n"),
    );
    write(
        &dir,
        "main.luau",
        "local t = 0\nfunction load() end\nfunction update(dt: number) t = t + 1 end\nfunction draw()\n  gfx.clear(0)\n  gfx.rect(t % 20, 10, 4, 4, 12)\nend\n",
    );
    dir
}

fn vfx_boom() -> &'static str {
    r#"schema = 1
name = "boom"
seed = 3

[curves.size]
keys = [
  { t = 0.0, value = 2.0 },
  { t = 1.0, value = 0.5 },
]
[curves.alpha]
keys = [
  { t = 0.0, value = 1.0 },
  { t = 1.0, value = 0.0 },
]
[curves.speed]
keys = [
  { t = 0.0, value = 1.0 },
  { t = 1.0, value = 0.3 },
]
[gradient]
colors = [11, 8]
policy = "step"

[[emitter]]
shape = "radial"
burst = true
continuous = false
count = 6
lifetime = [0.2, 0.3]
speed = [20.0, 40.0]
gravity = 80.0

[screen]
kind = "shake"
amplitude = 2.0
duration = 0.15

[[sound]]
name = "hit"
volume = 0.8
"#
}

#[test]
fn vfx_toml_drives_runtime_and_check_reports_dependencies() {
    let dir = basic_project("vfx-runtime", "\"juice\", \"audio\"");
    write(
        &dir,
        "main.luau",
        "function load() end\nfunction update(dt: number)\n  juice.fx(\"boom\", 10, 10)\nend\nfunction draw() gfx.clear(0) end\n",
    );
    write(&dir, "vfx/boom.toml", vfx_boom());
    let check = run_engine(&dir, &["check"]);
    assert_eq!(check.status.code(), Some(0), "{}", output(&check));
    let mut a = Project::build(&dir, 42).unwrap();
    a.run_frames(3).unwrap();
    let mut b = Project::build(&dir, 42).unwrap();
    b.run_frames(3).unwrap();
    assert_eq!(a.frame_hash, b.frame_hash, "VFX determinístico no runtime");
    assert!(
        a.played_sounds()
            .iter()
            .any(|(name, vol)| name == "hit" && (*vol - 0.8).abs() < 0.01),
        "composição som pelo mesmo TOML: {:?}",
        a.played_sounds()
    );
    let cycle = run_engine(&dir, &["cycle"]);
    assert_eq!(cycle.status.code(), Some(0), "{}", output(&cycle));

    // Erros de faixa/dependência/referência aparecem no check.
    write(
        &dir,
        "vfx/bad.toml",
        "schema = 1\nname = \"bad\"\n[[emitter]]\ncount = 999\n",
    );
    let bad = run_engine(&dir, &["check"]);
    assert_eq!(bad.status.code(), Some(1));
    assert!(output(&bad).contains("E160"), "{}", output(&bad));
    std::fs::remove_file(dir.join("vfx/bad.toml")).unwrap();
    write(
        &dir,
        "main.luau",
        "function update(dt: number) juice.fx(\"ghost\", 0, 0) end\n",
    );
    let missing = run_engine(&dir, &["check"]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(output(&missing).contains("E161"), "{}", output(&missing));
    assert!(output(&missing).contains("ghost"), "{}", output(&missing));
    write(
        &dir,
        "main.luau",
        "function update(dt: number) juice.fx(\"boom\", 10, 10) end\n",
    );
    write(
        &dir,
        "engine.toml",
        "name = \"p8\"\nfeatures = [\"juice\"]\n",
    );
    let no_audio = run_engine(&dir, &["check"]);
    assert_eq!(no_audio.status.code(), Some(1));
    assert!(output(&no_audio).contains("E161") && output(&no_audio).contains("audio"));
    write(
        &dir,
        "vfx/boom.toml",
        &vfx_boom().replace(
            "gravity = 80.0",
            "gravity = 80.0\ntexture = \"missing_tex\"",
        ),
    );
    write(
        &dir,
        "engine.toml",
        "name = \"p8\"\nfeatures = [\"juice\", \"audio\"]\n",
    );
    let missing_tex = run_engine(&dir, &["check"]);
    assert_eq!(missing_tex.status.code(), Some(1));
    assert!(output(&missing_tex).contains("missing_tex"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn hitstop_and_slowmo_are_simulation_domain_while_shake_does_not_skip_ticks() {
    let dir = basic_project("vfx-domain", "\"juice\"");
    write(
        &dir,
        "vfx/stop.toml",
        "schema = 1\nname = \"stop\"\n[[emitter]]\nburst = true\ncount = 1\n[screen]\nkind = \"hitstop\"\namplitude = 1.0\nduration = 0.05\n",
    );
    write(
        &dir,
        "main.luau",
        "local fired = false\nfunction load() end\nfunction update(dt: number)\n  if not fired then fired = true; juice.fx(\"stop\", 0, 0) end\nend\nfunction draw() gfx.clear(0) end\n",
    );
    let mut p = Project::build(&dir, 42).unwrap();
    p.run_frames(2).unwrap();
    assert!(p.trace.contains(&"hitstop"), "trace: {:?}", p.trace);

    write(
        &dir,
        "vfx/slow.toml",
        "schema = 1\nname = \"slow\"\n[[emitter]]\nburst = true\ncount = 1\n[screen]\nkind = \"slow_mo\"\namplitude = 0.5\nduration = 0.2\n",
    );
    write(
        &dir,
        "main.luau",
        "local fired = false\nfunction load() end\nfunction update(dt: number)\n  if not fired then fired = true; juice.fx(\"slow\", 0, 0) end\nend\nfunction draw() gfx.clear(0) end\n",
    );
    let mut s = Project::build(&dir, 42).unwrap();
    s.run_frames(2).unwrap();
    assert!(s.trace.contains(&"slowmo"), "trace: {:?}", s.trace);

    write(
        &dir,
        "vfx/shake.toml",
        "schema = 1\nname = \"shake\"\n[[emitter]]\nburst = true\ncount = 1\n[screen]\nkind = \"shake\"\namplitude = 2.0\nduration = 0.1\n",
    );
    write(
        &dir,
        "main.luau",
        "local fired = false\nfunction update(dt: number)\n  if not fired then fired = true; juice.fx(\"shake\", 0, 0) end\nend\nfunction draw() gfx.clear(0) end\n",
    );
    let mut sh = Project::build(&dir, 42).unwrap();
    sh.run_frames(2).unwrap();
    assert!(!sh.trace.contains(&"hitstop") && !sh.trace.contains(&"slowmo"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn scrub_restores_exact_hash_and_rejects_version_mix() {
    let dir = scratch("scrub");
    write(
        &dir,
        "engine.toml",
        "name = \"scrub\"\nscene = \"scenes/main.toml\"\n[input]\nright = [\"d\"]\n",
    );
    write(
        &dir,
        "scenes/main.toml",
        "schema = 1\n[[entities]]\nkey = \"player\"\ntags = [\"player\"]\n[entities.components.transform]\nx = 0\ny = 0\n",
    );
    write(
        &dir,
        "main.luau",
        "function load() end\nfunction update(dt: number)\n  local p = ent.each(\"player\")[1]\n  local x, y = ent.pos(p)\n  local step = 1\n  if input.down(\"right\") then step = 3 end\n  ent.set_pos(p, x + step, y)\nend\nfunction draw() gfx.clear(0) end\n",
    );
    let inputs = vec![
        (2u64, "d".to_string(), true),
        (6u64, "d".to_string(), false),
    ];
    let scrub = Scrubber::record(&dir, 42, 20, &inputs, 4, 8).unwrap();
    assert_eq!(scrub.hashes.len(), 21);
    for target in [0u64, 3, 5, 10, 20] {
        let report = scrub.scrub_to(&dir, target).unwrap();
        assert_eq!(report.tick, target);
        assert!(
            report.matched,
            "hash esperado no frame {target}: {report:?}"
        );
        assert_eq!(report.hash, report.expected_hash);
    }
    assert!(scrub_to_replayed(&scrub, &dir, 10));
    // Versão de código diferente = E166 (não mistura versões).
    write(
        &dir,
        "main.luau",
        "function load() end\nfunction update(dt: number)\n  local p = ent.each(\"player\")[1]\n  ent.set_pos(p, 0, 0)\nend\nfunction draw() gfx.clear(0) end\n",
    );
    let err = scrub.scrub_to(&dir, 10).unwrap_err();
    assert_eq!(err.code, "E166");
    std::fs::remove_dir_all(&dir).ok();
}

fn scrub_to_replayed(scrub: &Scrubber, dir: &Path, target: u64) -> bool {
    scrub
        .scrub_to(dir, target)
        .map(|r| r.replayed_frames > 0 || r.snapshot_tick == target)
        .unwrap_or(false)
}

#[test]
fn playtest_bot_trace_is_deterministic_read_only_and_written() {
    let dir = scratch("bot-trace");
    write(
        &dir,
        "engine.toml",
        "name = \"bot\"\nscene = \"scenes/main.toml\"\n[input]\nright = [\"d\"]\n",
    );
    write(
        &dir,
        "scenes/main.toml",
        "schema = 1\n[[entities]]\nkey = \"player\"\ntags = [\"player\"]\n[entities.components.transform]\nx = 0\ny = 0\n",
    );
    write(
        &dir,
        "main.luau",
        "function load() end\nfunction update(dt: number)\n  local p = ent.each(\"player\")[1]\n  local x, y = ent.pos(p)\n  local step = 1\n  if input.down(\"right\") then step = 2 end\n  ent.set_pos(p, x + step, y)\nend\nfunction draw() gfx.clear(0) end\n",
    );
    let a = app::playtest_execute(&dir, 42, 20, Some(2000)).unwrap();
    let b = app::playtest_execute(&dir, 42, 20, Some(2000)).unwrap();
    assert_eq!(a.inputs, b.inputs, "trace não altera inputs do bot");
    assert_eq!(a.hash, b.hash, "mesmo seed = mesmo hash");
    assert_eq!(a.trace.hash(), b.trace.hash());
    assert!(!a.trace.points.is_empty());
    assert!(!a.trace.heatmap.is_empty());
    let run = run_engine(&dir, &["playtest", "--frames", "20", "--seed", "42"]);
    assert_eq!(run.status.code(), Some(0), "{}", output(&run));
    let trace = std::fs::read_to_string(dir.join("out/playtest.trace.toon")).unwrap();
    assert!(
        trace.contains("points[") && trace.contains("heatmap["),
        "{trace}"
    );
    std::fs::remove_dir_all(&dir).ok();
}

fn parse_gif_meta(bytes: &[u8]) -> (u32, u32, usize, Vec<u16>) {
    assert_eq!(&bytes[0..6], b"GIF89a");
    let w = u16::from_le_bytes([bytes[6], bytes[7]]) as u32;
    let h = u16::from_le_bytes([bytes[8], bytes[9]]) as u32;
    let mut p = 13 + 3 * 32;
    let mut frames = 0usize;
    let mut delays = Vec::new();
    while p < bytes.len() {
        match bytes[p] {
            0x21 => {
                p += 1;
                let label = bytes[p];
                p += 1;
                if label == 0xF9 {
                    let size = bytes[p] as usize;
                    if size >= 4 {
                        delays.push(u16::from_le_bytes([bytes[p + 2], bytes[p + 3]]));
                    }
                    p += 1 + size;
                    if p < bytes.len() && bytes[p] == 0 {
                        p += 1;
                    }
                } else {
                    while p < bytes.len() && bytes[p] != 0 {
                        let n = bytes[p] as usize;
                        p += 1 + n;
                    }
                    p += 1;
                }
            }
            0x2C => {
                frames += 1;
                p += 10;
                p += 1; // min code size
                while p < bytes.len() && bytes[p] != 0 {
                    let n = bytes[p] as usize;
                    p += 1 + n;
                }
                p += 1;
            }
            0x3B => break,
            other => panic!("bloco GIF inesperado: {other}"),
        }
    }
    (w, h, frames, delays)
}

#[test]
fn record_exports_timed_gif_and_handles_mp4_limits() {
    let dir = basic_project("record", "");
    let out1 = dir.join("out/clip.gif");
    let rec = run_engine(
        &dir,
        &[
            "record",
            "--frames",
            "60",
            "--fps",
            "20",
            "--scale",
            "2",
            "--out",
            "out/clip.gif",
        ],
    );
    assert_eq!(rec.status.code(), Some(0), "{}", output(&rec));
    let bytes1 = std::fs::read(&out1).unwrap();
    let (w, h, frames, delays) = parse_gif_meta(&bytes1);
    assert_eq!((w, h), (640, 360));
    assert_eq!(frames, 20);
    assert!(
        delays.iter().all(|d| *d == 5),
        "20fps = 5cs/frame: {delays:?}"
    );
    assert_eq!(delays.iter().sum::<u16>() * 10, 1000, "60 ticks = 1s");
    let rec2 = run_engine(
        &dir,
        &[
            "record",
            "--frames",
            "60",
            "--fps",
            "20",
            "--scale",
            "2",
            "--out",
            "out/clip2.gif",
        ],
    );
    assert_eq!(rec2.status.code(), Some(0), "{}", output(&rec2));
    assert_eq!(
        bytes1,
        std::fs::read(dir.join("out/clip2.gif")).unwrap(),
        "GIF determinístico"
    );
    let overlay = run_engine(
        &dir,
        &[
            "record",
            "--frames",
            "10",
            "--fps",
            "10",
            "--overlay",
            "--out",
            "out/ov.gif",
        ],
    );
    assert_eq!(overlay.status.code(), Some(0), "{}", output(&overlay));
    let plain = run_engine(
        &dir,
        &[
            "record",
            "--frames",
            "10",
            "--fps",
            "10",
            "--out",
            "out/plain.gif",
        ],
    );
    assert_eq!(plain.status.code(), Some(0), "{}", output(&plain));
    assert_ne!(
        std::fs::read(dir.join("out/ov.gif")).unwrap(),
        std::fs::read(dir.join("out/plain.gif")).unwrap(),
        "overlay entra quando pedido"
    );

    // Opções inválidas falham antes de montar/alocar o projeto.
    let empty = scratch("record-invalid");
    let limits = run_engine(
        &empty,
        &["record", "--frames", "99999", "--out", "out/x.gif"],
    );
    assert_eq!(limits.status.code(), Some(1));
    assert!(output(&limits).contains("E162"), "{}", output(&limits));
    let ext = run_engine(&empty, &["record", "--out", "out/x.avi"]);
    assert_eq!(ext.status.code(), Some(1));
    assert!(output(&ext).contains("E162"));
    let bad_fps = run_engine(&empty, &["record", "--fps", "0", "--out", "out/x.gif"]);
    assert_eq!(bad_fps.status.code(), Some(2));

    // MP4 opcional: codec ausente informa dependência e não bloqueia PNG/GIF.
    let mp4 = Command::new(engine())
        .args(["record", "--frames", "2", "--out", "out/clip.mp4"])
        .current_dir(&dir)
        .env("ENGINE_FFMPEG", "genflust_ffmpeg_absent_xyz")
        .output()
        .unwrap();
    assert_eq!(mp4.status.code(), Some(1));
    let text = output(&mp4);
    assert!(text.contains("E165") && text.contains(".gif"), "{text}");
    let leftovers: Vec<_> = std::fs::read_dir(dir.join("out"))
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().contains("record-tmp"))
        .collect();
    assert!(leftovers.is_empty(), "temporários limpos");
    let shot = run_engine(
        &dir,
        &["screenshot", "--frames", "1", "--out", "out/shot.png"],
    );
    assert_eq!(shot.status.code(), Some(0), "screenshot segue funcionando");
    std::fs::remove_dir_all(&dir).ok();
    std::fs::remove_dir_all(&empty).ok();
}

#[test]
fn live_view_dashboard_metrics_panels_plugins_sound_and_package() {
    let dir = basic_project("live-dashboard", "");
    write(&dir, "engine.toml", "name = \"live\"\ntask = \"fase 8\"\n");
    let plugin = dir.join("plugins/custom");
    std::fs::create_dir_all(&plugin).unwrap();
    std::fs::write(
        plugin.join("plugin.toml"),
        "schema = 1\nname = \"custom\"\nversion = \"1.0.0\"\napi = \"^0.1\"\n[[live]]\nkind = \"panel\"\nid = \"custom_panel\"\ntitle = \"Custom\"\n",
    )
    .unwrap();
    std::fs::write(plugin.join("init.luau"), "scene.set(\"live\", true)\n").unwrap();
    let out = run_engine(
        &dir,
        &[
            "live",
            "--frames",
            "2",
            "--sound",
            "--budget",
            "5000",
            "--out",
            "out/live.png",
        ],
    );
    assert_eq!(out.status.code(), Some(0), "{}", output(&out));
    let text = output(&out);
    for needle in [
        "theme: default",
        "metrics:",
        "timeline:",
        "panels[",
        "sound:",
        "custom_panel",
        "bot:",
        "package: out/live-session.json",
        "enabled: true",
    ] {
        assert!(text.contains(needle), "faltou {needle}: {text}");
    }
    assert!(dir.join("out/live.png").is_file());
    let (w, h, _) = gfx::read_rgb(&dir.join("out/live.png")).unwrap();
    assert_eq!((w, h), (640, 360));
    let pkg = live::timelapse::SessionPackage::read(&dir.join("out/live-session.json")).unwrap();
    assert!(!pkg.events.is_empty());
    assert!(!pkg.captures.is_empty());
    assert!(!pkg.snapshots.is_empty());
    assert!(dir.join("out/live-snapshot.toml").is_file());
    let gaps = pkg.gaps(|p| dir.join(p).is_file());
    assert!(gaps.is_empty(), "pacote completo sem lacunas: {gaps:?}");

    // Plugin opcional inválido é removido com diagnóstico visível.
    let opt = dir.join("plugins/opt");
    std::fs::create_dir_all(&opt).unwrap();
    std::fs::write(
        opt.join("plugin.toml"),
        "schema = 1\nname = \"opt\"\nversion = \"1.0.0\"\napi = \"^0.1\"\noptional = true\n[[live]]\nkind = \"fx\"\nid = \"broken_fx\"\nrole = \"ok\"\n",
    )
    .unwrap();
    std::fs::write(opt.join("init.luau"), "scene.set(\"opt\", true)\n").unwrap();
    let opt_out = run_engine(
        &dir,
        &[
            "live",
            "--frames",
            "1",
            "--budget",
            "5000",
            "--out",
            "out/live2.png",
        ],
    );
    assert_eq!(opt_out.status.code(), Some(0), "{}", output(&opt_out));
    let text = output(&opt_out);
    assert!(text.contains("optional") && text.contains("opt"), "{text}");
    assert!(!text.contains("broken_fx"), "ferramenta quebrada removida");
    std::fs::remove_dir_all(&opt).unwrap();

    // Tema incompleto mantém legibilidade e informa campos inválidos.
    write(
        &dir,
        "theme.toml",
        "name = \"partial\"\nbg = 0\nok = 99\nfont = \"weird\"\n",
    );
    let themed = run_engine(
        &dir,
        &[
            "live",
            "--frames",
            "1",
            "--theme",
            "theme.toml",
            "--budget",
            "5000",
            "--out",
            "out/live3.png",
        ],
    );
    assert_eq!(themed.status.code(), Some(0), "{}", output(&themed));
    let text = output(&themed);
    assert!(text.contains("theme: partial"), "{text}");
    assert!(
        text.contains("ok=99") && text.contains("font"),
        "warnings: {text}"
    );

    // Plugin obrigatório inválido E162.
    let req = dir.join("plugins/req");
    std::fs::create_dir_all(&req).unwrap();
    std::fs::write(
        req.join("plugin.toml"),
        "schema = 1\nname = \"req\"\nversion = \"1.0.0\"\napi = \"^0.1\"\n[[live]]\nkind = \"nope\"\nid = \"x\"\n",
    )
    .unwrap();
    std::fs::write(req.join("init.luau"), "scene.set(\"req\", true)\n").unwrap();
    let fatal = run_engine(&dir, &["live", "--frames", "1"]);
    assert_eq!(fatal.status.code(), Some(1));
    assert!(output(&fatal).contains("E162"), "{}", output(&fatal));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn record_cancel_cleans_temp_and_example_vfx_is_valid() {
    let dir = basic_project("record-cancel", "");
    let gif = dir.join("out/cancel.gif");
    let opts = app::RecordOptions {
        frames: 10,
        fps: 10,
        scale: 1,
        overlay: false,
        select: None,
    };
    let err = app::run_options(&dir, 42, &opts, &gif, &|| true).unwrap_err();
    assert_eq!(err.code, "E164");
    assert!(!gif.exists(), "cancelamento não publica artefato parcial");
    let leftovers: Vec<_> = std::fs::read_dir(dir.join("out"))
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.file_name().to_string_lossy().contains("tmp"))
                .collect()
        })
        .unwrap_or_default();
    assert!(leftovers.is_empty(), "temporários limpos no cancelamento");
    let example = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .unwrap()
        .join("examples/vfx/explosion.toml");
    let doc = juice::load_vfx_file(&example).unwrap();
    assert_eq!(doc.name, "explosion");
    assert!(!doc.emitters.is_empty());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn live_window_rejects_out_and_requires_editor_when_missing() {
    let dir = basic_project("live-window-args", "");
    let both = run_engine(&dir, &["live", "--window", "--out", "out/live.png"]);
    assert_eq!(both.status.code(), Some(1));
    assert!(output(&both).contains("E110"), "{}", output(&both));
    #[cfg(not(feature = "editor"))]
    {
        let no_editor = run_engine(&dir, &["live", "--window"]);
        assert_eq!(no_editor.status.code(), Some(1));
        let text = output(&no_editor);
        assert!(
            text.contains("E150") && text.contains("--features editor"),
            "{text}"
        );
    }
    std::fs::remove_dir_all(&dir).ok();
}

#[cfg(not(feature = "editor"))]
#[test]
fn edit_vfx_requires_editor_feature() {
    let dir = basic_project("edit-vfx-off", "");
    let out = run_engine(&dir, &["edit", "vfx", "explosion"]);
    assert_eq!(out.status.code(), Some(1));
    let text = output(&out);
    assert!(
        text.contains("E150") && text.contains("--features editor"),
        "{text}"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[cfg(feature = "editor")]
#[test]
fn edit_vfx_validates_file_before_window() {
    let dir = basic_project("edit-vfx-on", "");
    let out = run_engine(&dir, &["edit", "vfx", "explosion"]);
    assert_eq!(out.status.code(), Some(1));
    let text = output(&out);
    assert!(
        text.contains("E151") && text.contains("explosion"),
        "{text}"
    );
    write(
        &dir,
        "vfx/explosion.toml",
        &vfx_boom().replace("name = \"boom\"", "name = \"explosion\""),
    );
    // Com feature editor, open_vfx_state valida e devolve estado sem abrir janela.
    let session = editor_gpui::open_vfx_state(&dir, "explosion").unwrap();
    assert_eq!(session.doc.name, "explosion");
    std::fs::remove_dir_all(&dir).ok();
}
