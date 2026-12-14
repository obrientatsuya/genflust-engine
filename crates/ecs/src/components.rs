//! Componentes opcionais (dados) do ECS (ENGINE_VISION2 §3.7). Os acessos
//! com validação ficam em `component_access`; nenhum ponteiro interno é exposto.
//!
//! Posição e velocidade usam Q16.16 (`Fixed`) para determinismo bit a bit
//! entre SOs (ADR 0005); conversão para f32/f64 só nas bordas.

use math::Fixed;

/// Posição no mundo (persistente).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Transform {
    pub x: Fixed,
    pub y: Fixed,
}

/// Referência a um asset por nome (persistente).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sprite {
    pub asset: String,
}

/// Intenção de movimento (persistente); o system aplica no tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Velocity {
    pub x: Fixed,
    pub y: Fixed,
}
