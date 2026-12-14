//! Contratos de fronteira (ENGINE_VISION2 §3.3): capacidades substituíveis
//! atrás de traits pequenas. Cada método descreve uma garantia observável;
//! a suíte de contrato roda contra fakes e implementações reais (#21).

use std::path::Path;

use crate::{Command, EngineError, Sprite, Value};

/// Consome o command buffer de um frame e produz um framebuffer observável.
///
/// Garantias: comandos são executados na ordem recebida; a mesma lista de
/// comandos + sprites produz o mesmo hash; `draw` não altera os comandos.
pub trait Renderer {
    fn draw(&mut self, commands: &[Command], sprites: &[Sprite]) -> Result<(), EngineError>;
    /// Hash determinístico do último frame desenhado (R7).
    fn frame_hash(&self) -> u64;
    /// Grava o último frame em PNG (cria o diretório quando necessário).
    fn save_png(&self, out: &Path) -> Result<(), EngineError>;
}

/// Resolve nomes de asset para índices estáveis e mantém o catálogo de sprites.
///
/// Garantias: `resolve` só devolve asset real; nome ausente nunca é erro
/// silencioso — `resolve_or_placeholder` devolve placeholder estável e o nome
/// para rótulo (§4.8).
pub trait AssetLoader {
    fn resolve(&self, name: &str) -> Option<u32>;
    fn sprite(&self, index: u32) -> Option<&Sprite>;
    fn sprites(&self) -> &[Sprite];
    fn resolve_or_placeholder(&mut self, name: &str) -> (u32, Option<String>);
}

/// Entrada do frame: consultas sem efeito colateral.
///
/// Garantias: `pressed`/`released` valem só no frame da transição; `axis`
/// devolve -1, 0 ou 1 quando as duas teclas estão mapeadas, sem alterar o
/// estado.
pub trait InputSource {
    fn down(&self, key: &str) -> bool;
    fn pressed(&self, key: &str) -> bool;
    fn released(&self, key: &str) -> bool;
    fn axis(&self, neg: &str, pos: &str) -> f32;
}

/// Saída de áudio: efeitos disparados pelo jogo, nunca pela observação.
pub trait AudioSink {
    fn play(&mut self, name: &str, volume: f32) -> Result<(), EngineError>;
    fn stop_all(&mut self);
}

/// Barramento de observação: recebe eventos tipados para logs/ferramentas.
/// O barramento carimba tick e sequência; a simulação nunca lê a fila (R9).
pub trait EventSink {
    fn emit(&mut self, kind: &str, payload: Value) -> Result<(), EngineError>;
}
