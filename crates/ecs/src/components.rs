//! Componentes opcionais (dados) do ECS (ENGINE_VISION2 §3.7). Os acessos
//! com validação ficam em `component_access`; nenhum ponteiro interno é exposto.

/// Posição no mundo (persistente).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Transform {
    pub x: f32,
    pub y: f32,
}

/// Referência a um asset por nome (persistente).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sprite {
    pub asset: String,
}

/// Intenção de movimento (persistente); o system aplica no tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Velocity {
    pub x: f32,
    pub y: f32,
}
