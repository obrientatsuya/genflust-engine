//! Orquestração do tick (ENGINE_VISION2 §3.2), ordem fixa e parte do contrato
//! de replay:
//!
//! 1. barreira (feita pelo `app` antes de `frame()`)
//! 2. input (coleta na fronteira; injetado pelo `app`)
//! 3. `update(dt)` + controladores
//! 4. systems Rust (nenhum habilitado na fase 1)
//! 5. `draw()` → command buffer
//! 6. raster → framebuffer → PNG | hash (feito pelo `app` depois de `frame()`)
//!
//! Os passos 3/5 são injetados pelo `app` (o core não importa backends, R4).

use api::EngineError;

/// Passo do tick: fechado sobre o que precisa (host, fila), sem compartilhar.
pub type Step = Box<dyn FnMut() -> Result<(), EngineError>>;

/// Estrutura do tick: passos opcionais injetados na ordem do contrato.
pub struct Tick {
    /// Coleta de input na fronteira do tick.
    pub input: Option<Step>,
    /// Entrega de mensagens/eventos do tick anterior (antes de update).
    pub deliver: Option<Step>,
    /// `update(dt)` do Luau + controladores ativos.
    pub update: Option<Step>,
    /// Systems Rust habilitados (movimento/colisão/relações) em batch.
    pub systems: Option<Step>,
    /// `draw()` do Luau (gera comandos, nunca altera a simulação — R9).
    pub draw: Option<Step>,
}

impl Default for Tick {
    fn default() -> Self {
        Self::new()
    }
}

impl Tick {
    pub fn new() -> Self {
        Self {
            input: None,
            deliver: None,
            update: None,
            systems: None,
            draw: None,
        }
    }

    pub fn set_input(&mut self, f: Step) {
        self.input = Some(f);
    }

    pub fn set_deliver(&mut self, f: Step) {
        self.deliver = Some(f);
    }

    pub fn set_update(&mut self, f: Step) {
        self.update = Some(f);
    }

    pub fn set_systems(&mut self, f: Step) {
        self.systems = Some(f);
    }

    pub fn set_draw(&mut self, f: Step) {
        self.draw = Some(f);
    }

    /// Executa um frame completo, na ordem fixa do contrato, registrando as
    /// fases em `trace` (observabilidade §3.9: trace de um tick).
    pub fn frame(&mut self, trace: &mut Vec<&'static str>) -> Result<(), EngineError> {
        if let Some(input) = &mut self.input {
            trace.push("input");
            input()?;
        }
        if let Some(deliver) = &mut self.deliver {
            trace.push("messages");
            deliver()?;
        }
        if let Some(update) = &mut self.update {
            trace.push("update");
            update()?;
        }
        if let Some(systems) = &mut self.systems {
            trace.push("systems");
            systems()?;
        }
        if let Some(draw) = &mut self.draw {
            trace.push("draw");
            draw()?;
        }
        Ok(())
    }
}
