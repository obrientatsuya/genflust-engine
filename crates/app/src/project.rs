//! Projeto carregado: composition root das capacidades (ENGINE_VISION2
//! §3.3 — só o `app` conhece impls concretas; aqui elas ficam reunidas).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use api::{Command, EngineError};
use assets::Registry;
use core::{Clock, Rng, Tick};
use ecs::World;
use events::EventBus;
use gfx::{Framebuffer, Palette, Raster};
use input::InputState;
use script::ScriptHost;

use cli::EngineConfig;

use crate::project_mount::{available_features, load_assets, mount_scene, wire_tick};

/// Erro de montagem do projeto é o próprio `EngineError` (R13) — sem wrapper.
pub type BuildResult = Result<Project, EngineError>;

/// Caminho de arquivo do projeto: relativo, sem escapar da raiz (ENG-01-05-S02).
/// Absolutos e `..` são rejeitados com diagnóstico.
pub fn project_path(root: &Path, rel: &str) -> Result<PathBuf, EngineError> {
    let p = Path::new(rel);
    let escapes = p.is_absolute()
        || p.components()
            .any(|c| matches!(c, std::path::Component::ParentDir));
    if escapes {
        return Err(EngineError::new(
            "E023",
            format!("caminho fora do projeto: {rel}"),
            "use caminhos relativos dentro da pasta do projeto (sem .. nem absoluto)",
        )
        .at("engine.toml", 0));
    }
    Ok(root.join(p))
}

pub struct Project {
    palette: Palette,
    pub world: Arc<Mutex<World>>,
    pub registry: Arc<Mutex<Registry>>,
    pub input: Arc<Mutex<InputState>>,
    /// Barramento de observação (subscritores só em ferramentas; R9).
    pub events: EventBus,
    last_entities: BTreeSet<u64>,
    host: Rc<ScriptHost>,
    pub clock: Clock,
    tick: Tick,
    framebuffer: Framebuffer,
    raster: Raster,
    commands: Arc<Mutex<Vec<Command>>>,
    /// Captura opt-in de inputs (`run --record`); `None` não custa nada.
    capture: Option<crate::capture::Capture>,
    /// Medição opt-in de fases (`engine profile`); desligada não chama clock.
    profile: Option<crate::profile::Profile>,
    /// `load()` só roda uma vez, mesmo chamando `run_frames` várias vezes.
    loaded: bool,
    seed: u64,
    /// Hash do último frame rasterizado (contrato de replay, R7).
    pub frame_hash: u64,
    /// Fases do último tick, na ordem executada (trace de um tick).
    pub trace: Vec<&'static str>,
}

impl Project {
    /// Monta o projeto em `root` (cwd). Seed fixa por padrão (R7).
    pub fn build(root: &Path, seed: u64) -> BuildResult {
        let config = EngineConfig::load(root)?;
        config.validate_features(&available_features())?;

        let palette = match &config.palette {
            Some(p) => Palette::load(&project_path(root, p)?)?,
            None => Palette::default(),
        };

        let world = mount_scene(root, &config)?;
        let registry = load_assets(root, &palette)?;

        let rng = Arc::new(Mutex::new(Rng::new(seed)));
        let commands: Arc<Mutex<Vec<Command>>> = Arc::new(Mutex::new(Vec::new()));
        let registry = Arc::new(Mutex::new(registry));
        let input = Arc::new(Mutex::new(InputState::with_bindings(config.input.clone())));
        let in_draw = Arc::new(std::sync::atomic::AtomicBool::new(false));

        let host = Rc::new(ScriptHost::new(
            &root.join("main.luau"),
            world.clone(),
            rng.clone(),
            commands.clone(),
            registry.clone(),
            input.clone(),
            in_draw,
        )?);
        let tick = wire_tick(&host, &commands, &input);

        Ok(Self {
            palette,
            world,
            registry,
            input,
            events: EventBus::default(),
            last_entities: BTreeSet::new(),
            host,
            clock: Clock::new(),
            tick,
            framebuffer: Framebuffer::new(),
            raster: Raster::new(),
            commands,
            capture: None,
            profile: None,
            loaded: false,
            seed,
            frame_hash: 0,
            trace: Vec::new(),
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

    fn run_inner(&mut self, frames: u64) -> Result<(), EngineError> {
        if !self.loaded {
            self.host.call_load()?;
            self.loaded = true;
            crate::observe::run_started(&mut self.events, self.clock.frame, self.seed, frames);
        }
        let profiling = self.profile.is_some();
        for _ in 0..frames {
            let t0 = profiling.then(Instant::now);
            self.trace.clear();
            self.trace.push("barrier");
            self.world.lock().expect("poisoned").barrier();
            if self.events.has_subscribers() {
                let world = self.world.lock().expect("poisoned");
                crate::observe::entities(
                    &mut self.events,
                    &world,
                    &mut self.last_entities,
                    self.clock.frame,
                )?;
            }
            let t1 = profiling.then(Instant::now);
            self.tick.frame(&mut self.trace)?;
            let t2 = profiling.then(Instant::now);
            self.trace.push("raster");
            {
                let commands = self.commands.lock().expect("poisoned");
                let registry = self.registry.lock().expect("poisoned");
                self.raster
                    .exec(&commands, registry.sprites(), &mut self.framebuffer);
            }
            let t3 = profiling.then(Instant::now);
            self.trace.push("hash");
            self.frame_hash = gfx::frame_hash(&self.framebuffer);
            crate::observe::state_changed(&mut self.events, self.clock.frame, self.frame_hash)?;
            let t4 = profiling.then(Instant::now);
            if let Some(profile) = self.profile.as_mut() {
                profile.add(
                    crate::profile::since(t0, t1),
                    crate::profile::since(t1, t2),
                    crate::profile::since(t2, t3),
                    crate::profile::since(t3, t4),
                );
            }
            if let Some(capture) = self.capture.as_mut() {
                capture.flush()?;
            }
            self.clock.advance();
        }
        crate::observe::run_finished(&mut self.events, self.clock.frame, frames, self.frame_hash);
        Ok(())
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

    /// Enfileira uma transição para a próxima fronteira (replay/testes).
    pub fn queue_input(&mut self, key: &str, down: bool) {
        self.input.lock().expect("poisoned").queue(key, down);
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

    /// Expande o frame atual para o buffer RGBA `0x00RRGGBB` da janela
    /// (escala inteira + letterbox). O backend só apresenta; a rasterização
    /// continua neste framebuffer indexado (R9).
    pub fn window_buffer(&self, window_w: u32, window_h: u32) -> Result<Vec<u32>, EngineError> {
        let viewport = window::Viewport::fit(
            window_w,
            window_h,
            self.framebuffer.width as u32,
            self.framebuffer.height as u32,
        );
        window::render_scaled(
            self.framebuffer.pixels(),
            self.framebuffer.width as u32,
            self.framebuffer.height as u32,
            &self.palette,
            window_w,
            window_h,
            viewport,
        )
    }
}

impl window::FrameSource for Project {
    fn tick(&mut self) -> Result<(), EngineError> {
        self.run_frames(1)
    }

    fn present(&self, window_w: u32, window_h: u32) -> Result<Vec<u32>, EngineError> {
        self.window_buffer(window_w, window_h)
    }

    fn input(&self) -> Arc<Mutex<InputState>> {
        self.input.clone()
    }

    fn finish(&mut self) -> Result<(), EngineError> {
        self.finish_recording()
    }
}

pub use crate::project_mount::validate_world;
