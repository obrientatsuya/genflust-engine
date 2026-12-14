//! Contratos de fronteira (#19/#21): os mesmos casos da suíte rodam contra
//! fakes e contra as implementações de referência (gfx/assets). O fake abaixo
//! precisa cumprir o contrato público, não apenas "não falhar".

use std::path::Path;

use api::{
    AssetLoader, AudioSink, Command, EngineError, EventSink, InputSource, Renderer, Sprite, Value,
};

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
        self.hash = fake_hash(commands, sprites);
        Ok(())
    }

    fn frame_hash(&self) -> u64 {
        self.hash
    }

    fn save_png(&self, out: &Path) -> Result<(), EngineError> {
        if let Some(parent) = out.parent()
            && !parent.as_os_str().is_empty()
            && !parent.exists()
        {
            std::fs::create_dir_all(parent).map_err(|e| {
                EngineError::new(
                    "E103",
                    format!("não consegui criar {}: {e}", parent.display()),
                    "verifique permissões de escrita",
                )
            })?;
        }
        std::fs::write(out, b"fake-png").map_err(|e| {
            EngineError::new(
                "E103",
                format!("não consegui gravar PNG: {e}"),
                "escolha outro caminho",
            )
        })
    }
}

/// Hash de teste sensível ao conteúdo e à ordem dos comandos.
fn fake_hash(commands: &[Command], sprites: &[Sprite]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for byte in format!("{commands:?}{sprites:?}").bytes() {
        h ^= u64::from(byte);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Renderer que ignora o conteúdo: a suíte precisa reprovar.
#[derive(Default)]
struct BrokenRenderer {
    hash: u64,
}

impl Renderer for BrokenRenderer {
    fn draw(&mut self, commands: &[Command], _sprites: &[Sprite]) -> Result<(), EngineError> {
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
fn renderer_contract_holds_for_fake() {
    contract_suite::renderer_contract(FakeRenderer::default);
}

#[test]
#[should_panic(expected = "ordem dos comandos deve ser observável")]
fn renderer_suite_rejects_backend_that_ignores_commands() {
    contract_suite::renderer_contract(BrokenRenderer::default);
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
fn asset_loader_contract_holds_for_fake() {
    contract_suite::asset_loader_contract(FakeAssets::default);
}

/// Loader que cria placeholder novo a cada chamada: a suíte precisa reprovar.
#[derive(Default)]
struct BrokenAssets {
    sprites: Vec<Sprite>,
}

impl AssetLoader for BrokenAssets {
    fn resolve(&self, _name: &str) -> Option<u32> {
        None
    }

    fn sprite(&self, index: u32) -> Option<&Sprite> {
        self.sprites.get(index as usize)
    }

    fn sprites(&self) -> &[Sprite] {
        &self.sprites
    }

    fn resolve_or_placeholder(&mut self, name: &str) -> (u32, Option<String>) {
        let index = self.sprites.len() as u32;
        self.sprites.push(Sprite::placeholder8(name));
        (index, Some(name.to_string()))
    }
}

#[test]
#[should_panic(expected = "placeholder tem índice estável")]
fn asset_suite_rejects_placeholder_recreated_every_call() {
    contract_suite::asset_loader_contract(BrokenAssets::default);
}

struct FakeInput {
    down: Vec<String>,
    pressed: Vec<String>,
    released: Vec<String>,
}

impl FakeInput {
    fn new(down: &[&str], pressed: &[&str], released: &[&str]) -> Self {
        Self {
            down: down.iter().map(|s| s.to_string()).collect(),
            pressed: pressed.iter().map(|s| s.to_string()).collect(),
            released: released.iter().map(|s| s.to_string()).collect(),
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

    fn released(&self, key: &str) -> bool {
        self.released.iter().any(|k| k == key)
    }

    fn axis(&self, neg: &str, pos: &str) -> f32 {
        f32::from(self.down(pos) as u8) - f32::from(self.down(neg) as u8)
    }
}

#[test]
fn input_contract_holds_for_fake() {
    let input = FakeInput::new(&["right"], &["jump"], &["left"]);
    contract_suite::input_contract(&input, "right", "jump", "left");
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
fn audio_contract_holds_for_fake() {
    let mut audio = FakeAudio::default();
    contract_suite::audio_contract(&mut audio);
    assert_eq!(audio.played, vec![("coin".to_string(), 0.5)]);
    assert_eq!(audio.stopped, 2);
}

#[derive(Default)]
struct FakeEventSink {
    events: Vec<(String, Value)>,
}

impl EventSink for FakeEventSink {
    fn emit(&mut self, kind: &str, payload: Value) -> Result<(), EngineError> {
        self.events.push((kind.to_string(), payload));
        Ok(())
    }
}

#[test]
fn event_sink_contract_preserves_kind_and_payload() {
    let mut sink = FakeEventSink::default();
    sink.emit("state_changed", Value::s("ok")).expect("fake");
    assert_eq!(
        sink.events,
        vec![("state_changed".to_string(), Value::s("ok"))]
    );
}
