//! ENG-02-02-S02: o frame indexado vira buffer RGBA da janela com escala
//! inteira, sem alterar a simulação.

use std::path::PathBuf;

use app::Project;
use gfx::Palette;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("genflust-window-{}-{name}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

#[test]
fn window_buffer_scales_the_frame_with_letterbox() {
    let dir = scratch("scale");
    std::fs::write(dir.join("engine.toml"), "name = \"window\"\n").unwrap();
    std::fs::write(
        dir.join("main.luau"),
        "function update(dt) end\nfunction draw() gfx.clear(1) end\n",
    )
    .unwrap();

    let mut project = Project::build(&dir, 42).expect("projeto monta");
    project.run_frames(1).expect("frame");
    let buffer = project.window_buffer(640, 360).expect("buffer");

    assert_eq!(buffer.len(), 640 * 360);
    let color = Palette::default().rgba(1);
    let rgb = (u32::from(color.r) << 16) | (u32::from(color.g) << 8) | u32::from(color.b);
    assert_eq!(buffer[0], rgb, "nearest preserva a cor do framebuffer");

    std::fs::remove_dir_all(&dir).ok();
}
