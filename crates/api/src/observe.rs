//! Contratos de observação do Live View (ENGINE_VISION2 §7.2 / ENG-08-04):
//! painéis e efeitos só leem eventos tipados e desenham na própria ferramenta;
//! nenhum método recebe mundo, RNG, comandos ou qualquer mutação de simulação.
use crate::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct ObservationEvent {
    pub kind: String,
    pub tick: u64,
    pub origin: String,
    pub sequence: u64,
    pub payload: Value,
}

impl ObservationEvent {
    pub fn field(&self, key: &str) -> Option<String> {
        let Value::Map(items) = &self.payload else {
            return None;
        };
        items
            .iter()
            .find(|(k, _)| k == key)
            .and_then(|(_, v)| match v {
                Value::Str(s) if !s.is_empty() => Some(s.clone()),
                Value::Int(i) => Some(i.to_string()),
                Value::Bool(b) => Some(b.to_string()),
                _ => None,
            })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelContext {
    pub theme: String,
    pub calm: bool,
    pub tick: u64,
    pub task: String,
    pub revision: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelLine {
    pub role: &'static str,
    pub icon: &'static str,
    pub title: String,
    pub detail: String,
    pub tick: u64,
}

/// Painel plugável: recebe eventos (somente leitura) e devolve linhas para a
/// UI desenhar. Não tem acesso a simulação nem a comandos de gameplay.
pub trait Panel {
    fn id(&self) -> &str;
    fn title(&self) -> &str;
    fn on_event(&mut self, event: &ObservationEvent);
    fn render(&self, context: &PanelContext) -> Vec<PanelLine>;
    fn clear(&mut self) {}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FxSignal {
    pub role: &'static str,
    pub icon: &'static str,
    pub color: u8,
    pub duration_ms: u32,
    pub shake: bool,
    pub motion: bool,
}

/// Efeito visual/sonoro plugável do Live View: lê o evento e devolve um sinal
/// curto (≤400ms) desenhado na ferramenta, nunca no framebuffer do jogo.
pub trait Fx {
    fn id(&self) -> &str;
    fn on_event(&mut self, event: &ObservationEvent) -> Option<FxSignal>;
    fn tick(&mut self, dt_ms: u32);
    fn active(&self) -> Option<FxSignal>;
    fn reset(&mut self) {}
}
