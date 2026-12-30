//! Núcleo (docs/visao.md §3.2/§3.7): relógio fixo, RNG semeado, cena
//! implícita + cena TOML e barreiras do tick.
//!
//! O núcleo não importa backends nem ferramentas (R4): a orquestração do tick
//! recebe os passos por injeção (o `app` conecta Luau/render).

mod clock;
mod game_bus;
pub mod math;
pub mod path;
pub mod presets;
mod rng;
mod scene;
mod tick;

pub use clock::Clock;
pub use ecs::PropValue;
pub use game_bus::{
    BusSnapshot, EventSnapshot, GameBus, GameEvent, Message, MessageSnapshot, Observation, Payload,
    validate_message,
};
pub use math::Fixed;
pub use presets::{NAMES as PRESET_NAMES, Preset};
pub use rng::Rng;
pub use scene::{
    Scene, SceneCollider, SceneComponents, SceneController, SceneEntity, SceneMessage, SceneSprite,
    SceneTransform, SceneVelocity,
};
pub use tick::{Step, Tick};

pub const DEFAULT_SEED: u64 = 42;
/// Taxa fixa da simulação (Hz), espelhando o `TICK_DT` Q16.16.
pub const FIXED_TICK_HZ: u32 = 60;
