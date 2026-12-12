//! Contratos de fronteira (#19): os fakes provam as garantias observáveis
//! antes de existir backend real. A suíte roda a mesma assinatura contra as
//! implementações de referência em #21.

use std::path::Path;

use api::{AssetLoader, AudioSink, Command, EngineError, InputSource, Renderer, Sprite};

#[derive(Default)]
struct FakeRenderer {
    commands: Vec<Command>,
    sprites: Vec<Sprite>,
    hash: u64,
}

impl Renderer for FakeRenderer {
    fn draw(&mut self, commands: &[Command], sprites: &[Sprite]) -> Result<(), EngineError> {
        self.commands = commands.to_vec();
        self.sprites = sprites.to_vec();
        self.hash = commands.len() as u64;
        Ok(())
    }

    fn frame_hash(&self) -> u64 {
        self.hash
    }

    fn save_png(&self, _out: &Path) -> Result<(), EngineError> {
        Ok(())
    }
}

#[test]
fn renderer_contract_preserves_command_order_and_sprite_table() {
    let mut renderer = FakeRenderer::default();
    let sprites = vec![Sprite::solid(2, 2, 3)];
    let commands = vec![
        Command::Clear { color: 1 },
        Command::Spr {
            index: 0,
            x: 4,
            y: 5,
            flipx: false,
            flipy: false,
            label: None,
        },
    ];

    renderer.draw(&commands, &sprites).expect("software fake");
    assert_eq!(renderer.commands, commands);
    assert_eq!(renderer.sprites, sprites);
    assert_eq!(renderer.frame_hash(), 2);
}

#[derive(Default)]
struct FakeAssets {
    sprites: Vec<Sprite>,
    real: Vec<(String, u32)>,
    placeholders: Vec<(String, u32)>,
}

impl AssetLoader for FakeAssets {
    fn resolve(&self, name: &str) -> Option<u32> {
        self.real
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, index)| *index)
    }

    fn sprite(&self, index: u32) -> Option<&Sprite> {
        self.sprites.get(index as usize)
    }

    fn sprites(&self) -> &[Sprite] {
        &self.sprites
    }

    fn resolve_or_placeholder(&mut self, name: &str) -> (u32, Option<String>) {
        if let Some(index) = self.resolve(name) {
            return (index, None);
        }
        if let Some((_, index)) = self.placeholders.iter().find(|(n, _)| n == name) {
            return (*index, Some(name.to_string()));
        }
        let index = self.sprites.len() as u32;
        self.sprites.push(Sprite::placeholder8(name));
        self.placeholders.push((name.to_string(), index));
        (index, Some(name.to_string()))
    }
}

#[test]
fn asset_loader_contract_is_stable_for_missing_names() {
    let mut assets = FakeAssets::default();
    let (first, label) = assets.resolve_or_placeholder("hero");
    assert_eq!(label.as_deref(), Some("hero"));
    assert!(assets.sprite(first).is_some());
    assert_eq!(assets.resolve("hero"), None);

    let (again, label) = assets.resolve_or_placeholder("hero");
    assert_eq!(first, again);
    assert_eq!(label.as_deref(), Some("hero"));
    assert_eq!(assets.sprites().len(), 1);
}

struct FakeInput {
    down: Vec<String>,
    pressed: Vec<String>,
}

impl FakeInput {
    fn new(down: &[&str], pressed: &[&str]) -> Self {
        Self {
            down: down.iter().map(|s| s.to_string()).collect(),
            pressed: pressed.iter().map(|s| s.to_string()).collect(),
        }
    }
}

impl InputSource for FakeInput {
    fn down(&self, key: &str) -> bool {
        self.down.iter().any(|k| k == key)
    }

    fn pressed(&self, key: &str) -> bool {
        self.pressed.iter().any(|k| k == key)
    }

    fn axis(&self, neg: &str, pos: &str) -> f32 {
        f32::from(self.down(pos) as u8) - f32::from(self.down(neg) as u8)
    }
}

#[test]
fn input_contract_reports_held_pressed_and_axis() {
    let input = FakeInput::new(&["right"], &["jump"]);
    assert!(input.down("right"));
    assert!(!input.down("left"));
    assert!(input.pressed("jump"));
    assert_eq!(input.axis("left", "right"), 1.0);
    assert_eq!(input.axis("right", "left"), -1.0);
}

#[derive(Default)]
struct FakeAudio {
    played: Vec<(String, f32)>,
    stopped: usize,
}

impl AudioSink for FakeAudio {
    fn play(&mut self, name: &str, volume: f32) -> Result<(), EngineError> {
        self.played.push((name.to_string(), volume));
        Ok(())
    }

    fn stop_all(&mut self) {
        self.stopped += 1;
    }
}

#[test]
fn audio_contract_records_play_and_stop() {
    let mut audio = FakeAudio::default();
    audio.play("coin", 0.5).expect("fake sink");
    audio.stop_all();
    assert_eq!(audio.played, vec![("coin".to_string(), 0.5)]);
    assert_eq!(audio.stopped, 1);
}
