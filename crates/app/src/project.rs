//! Projeto carregado: composition root das capacidades (ENGINE_VISION2
//! §3.3 — só o `app` conhece impls concretas; aqui elas ficam reunidas).

#[path = "project_extra.rs"]
mod extra;
#[path = "project_pak.rs"]
pub(crate) mod pak;
#[path = "project_run.rs"]
mod run;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use api::{Command, EngineError};
use assets::Registry;
use audio::Mixer;
use core::{Clock, GameBus, Rng, Tick};
use ecs::World;
use events::EventBus;
use gfx::{Framebuffer, Palette, Raster};
use input::InputState;
use juice::Juice;
use script::ScriptHost;

use cli::EngineConfig;

use crate::project_mount::{available_features, load_assets, mount_scene, wire_tick};

/// Erro de montagem do projeto é o próprio `EngineError` (R13) — sem wrapper.
pub type BuildResult = Result<Project, EngineError>;

pub use extra::project_path;

pub struct Project {
    palette: Palette,
    pub world: Arc<Mutex<World>>,
    pub registry: Arc<Mutex<Registry>>,
    pub rng: Arc<Mutex<Rng>>,
    /// Cena atual (caminho relativo/schema); vazio = cena implícita.
    pub scene: String,
    pub input: Arc<Mutex<InputState>>,
    /// Barramento de observação (subscritores só em ferramentas; R9).
    pub events: EventBus,
    /// Filas de gameplay (mensagens/eventos) entregues no próximo tick.
    pub bus: Arc<Mutex<GameBus>>,
    pub(crate) last_entities: BTreeSet<u64>,
    pub(crate) host: Rc<ScriptHost>,
    pub clock: Clock,
    tick: Tick,
    framebuffer: Framebuffer,
    raster: Raster,
    pub(crate) commands: Arc<Mutex<Vec<Command>>>,
    root: PathBuf,
    /// Captura opt-in de inputs (`run --record`); `None` não custa nada.
    capture: Option<crate::capture::Capture>,
    /// Medição opt-in de fases (`engine profile`); desligada não chama clock.
    profile: Option<crate::profile::Profile>,
    /// Overlay de depuração opt-in (`--overlay`).
    overlay: Option<crate::overlay::Overlay>,
    /// `load()` só roda uma vez, mesmo chamando `run_frames` várias vezes.
    pub(crate) loaded: bool,
    pub(crate) seed: u64,
    /// Hash do último frame rasterizado (contrato de replay, R7).
    pub frame_hash: u64,
    /// Fases do último tick, na ordem executada (trace de um tick).
    pub trace: Vec<&'static str>,
    /// Invariantes declarativas (`invariants.toml`), vazias sem custo.
    pub(crate) invariants: crate::invariants::InvariantSet,
    /// Buffer de rewind opt-in (`engine rewind --frames`/dev/playtest).
    pub(crate) rewind: Option<crate::rewind::RewindState>,
    /// Identidade do código/assets (valida restauração de snapshot).
    pub(crate) code_hash: String,
    pub(crate) assets_hash: String,
    /// Plugins carregados/desativados nesta sessão.
    pub(crate) plugins: crate::plugins::PluginHost,
    /// Capacidades opcionais (fase 6): `None` quando o projeto não declara.
    pub(crate) juice: Option<Arc<Mutex<Juice>>>,
    pub(crate) audio: Option<Arc<Mutex<Mixer>>>,
    /// Backing pak when running a packaged project (None for sources).
    pub(crate) pak: Option<Arc<::pak::Pak>>,
}

impl Project {
    /// Monta o projeto em `root` (cwd). Seed fixa por padrão (R7).
    pub fn build(root: &Path, seed: u64) -> BuildResult {
        if pak::is_package(root) {
            return pak::build(root, seed);
        }
        let config = EngineConfig::load(root)?;
        let available = available_features();
        config.validate_features(&available)?;
        registry::resolve(&config.features, &available)?;
        crate::plugins::validate_native(&config, &available)?;
        let invariants = crate::invariants::InvariantSet::load(root)?;
        let (code_hash, assets_hash) = crate::fingerprint::project_hashes(root);

        let palette = match &config.palette {
            Some(p) => Palette::load(&project_path(root, p)?)?,
            None => Palette::default(),
        };
        let (res_w, res_h) = config.resolution();

        let world = mount_scene(root, &config)?;
        let registry = load_assets(root, &palette)?;
        crate::project_mount::apply_asset_sockets(&world, &registry)?;

        let rng = Arc::new(Mutex::new(Rng::new(seed)));
        let commands: Arc<Mutex<Vec<Command>>> = Arc::new(Mutex::new(Vec::new()));
        let registry = Arc::new(Mutex::new(registry));
        let input = Arc::new(Mutex::new(InputState::with_bindings(config.input.clone())));
        let in_draw = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let bus = Arc::new(Mutex::new(GameBus::new(4096)));
        let has_audio = config.features.iter().any(|f| f == "audio");
        let has_juice = config.features.iter().any(|f| f == "juice");
        let audio = has_audio.then(|| Arc::new(Mutex::new(Mixer::new())));
        let juice = if has_juice {
            let (effects, errors) = juice::load_vfx_dir(root);
            if let Some(err) = errors.into_iter().next() {
                return Err(err);
            }
            let mut state = Juice::new();
            state.set_effects(effects);
            state.set_audio_available(has_audio);
            Some(Arc::new(Mutex::new(state)))
        } else {
            None
        };

        let host = Rc::new(ScriptHost::new_with_limit(
            &root.join("main.luau"),
            world.clone(),
            rng.clone(),
            commands.clone(),
            registry.clone(),
            input.clone(),
            in_draw,
            bus.clone(),
            juice.clone(),
            audio.clone(),
            config.script.memory_limit_bytes(),
        )?);
        let tick = wire_tick(&host, &commands, &input, &world, &bus);
        let plugins = crate::plugins::PluginHost::load(root, &config, &host)?;

        Ok(Self {
            palette,
            world,
            registry,
            rng: rng.clone(),
            scene: config.scene.clone().unwrap_or_default(),
            input,
            events: EventBus::default(),
            bus,
            last_entities: BTreeSet::new(),
            host,
            clock: Clock::new(),
            tick,
            framebuffer: Framebuffer::with_size(res_w as usize, res_h as usize),
            raster: Raster::new(),
            commands,
            root: root.to_path_buf(),
            capture: None,
            profile: None,
            overlay: None,
            loaded: false,
            seed,
            frame_hash: 0,
            trace: Vec::new(),
            invariants,
            rewind: None,
            code_hash,
            assets_hash,
            plugins,
            juice,
            audio,
            pak: None,
        })
    }

    /// `load()` + N frames + raster + hash (contrato de replay, R7).
    /// `trace` registra as fases do último tick, na ordem executada.
    pub fn run_frames(&mut self, frames: u64) -> Result<(), EngineError> {
        let result = self.run_inner(frames);
        if let Err(error) = &result {
            crate::observe::error(&mut self.events, self.clock.frame, error);
        }
        result
    }

    /// Ativa a captura de inputs; o JSONL acompanha os ticks e o TOON sai em
    /// `finish_recording` (E108 em caminho/arquivo inválido).
    pub fn start_recording(&mut self, out: &Path) -> Result<(), EngineError> {
        if self.capture.is_some() {
            return Err(EngineError::new(
                "E108",
                "captura de inputs já está ativa",
                "finalize a sessão atual antes de iniciar outra",
            ));
        }
        self.capture = Some(crate::capture::Capture::start(
            self.input.clone(),
            self.seed,
            out,
        )?);
        Ok(())
    }

    /// Encerra a captura e grava `inputs.toon`; sem captura é no-op.
    pub fn finish_recording(&mut self) -> Result<(), EngineError> {
        if let Some(capture) = self.capture.take() {
            capture.finish(self.clock.frame, self.frame_hash)?;
        }
        Ok(())
    }

    /// Liga a medição por fase no próximo `run_frames`.
    pub fn start_profiling(&mut self) {
        self.profile = Some(crate::profile::Profile::new());
    }

    /// Retira a medição acumulada (None se `start_profiling` não foi chamado).
    pub fn take_profile(&mut self) -> Option<crate::profile::Profile> {
        self.profile.take()
    }

    /// Liga o overlay de depuração; `selected` destaca um handle bruto.
    pub fn set_overlay(&mut self, selected: Option<u64>) {
        self.overlay = Some(crate::overlay::Overlay { selected });
    }

    /// Enfileira uma transição para a próxima fronteira (replay/testes).
    pub fn queue_input(&mut self, key: &str, down: bool) {
        self.input.lock().expect("poisoned").queue(key, down);
    }

    /// Enfileira uma transição de um jogador específico (rede/rollback).
    pub fn queue_input_for(&mut self, player: u8, key: &str, down: bool) {
        self.input
            .lock()
            .expect("poisoned")
            .queue_for(player, key, down);
    }

    /// Avança exatamente um tick com as transições explícitas fornecidas
    /// (passo puro para rollback/rede; nada de teclado/relógio).
    pub fn tick_with_inputs(&mut self, inputs: &[(u8, String, bool)]) -> Result<(), EngineError> {
        for (player, key, down) in inputs {
            self.queue_input_for(*player, key, *down);
        }
        self.run_frames(1)
    }

    /// Framebuffer do último tick (observação read-only, R9).
    pub fn framebuffer(&self) -> &Framebuffer {
        &self.framebuffer
    }

    /// Paleta ativa do projeto (conversão de cor fica na ferramenta).
    pub fn palette(&self) -> &Palette {
        &self.palette
    }

    /// Escreve o frame atual como PNG (cria o diretório de saída se faltar).
    pub fn save_png(&self, out: &Path) -> Result<(), EngineError> {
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
        gfx::write_png(&self.framebuffer, &self.palette, out)
    }
}

pub use crate::project_mount::validate_world;

pub(crate) fn prop_value(value: &ecs::PropValue) -> api::Value {
    match value {
        ecs::PropValue::Bool(v) => api::Value::Bool(*v),
        ecs::PropValue::Int(v) => api::Value::Int(*v),
        ecs::PropValue::Float(v) => api::Value::s(v.to_string()),
        ecs::PropValue::Str(v) => api::Value::s(v),
    }
}
