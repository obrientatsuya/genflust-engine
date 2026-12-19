//! Presets são kits de dados (§3.8): defaults de componentes/controlador.
//! Nunca são classes do núcleo — a cena pode sobrescrever qualquer campo.

/// Defaults de um preset. Campos opcionais omitem o componente.
pub struct Preset {
    pub tags: &'static [&'static str],
    pub transform: Option<(math::Fixed, math::Fixed)>,
    pub sprite: Option<&'static str>,
    pub collider: Option<(math::Fixed, math::Fixed, bool)>,
    pub controller: Option<&'static str>,
    pub events: &'static [&'static str],
    pub props: &'static [(&'static str, f64)],
    pub audio_source: Option<(&'static str, f32, &'static str)>,
}

const fn kit(
    tags: &'static [&'static str],
    sprite: Option<&'static str>,
    collider: Option<(math::Fixed, math::Fixed, bool)>,
    controller: Option<&'static str>,
) -> Preset {
    Preset {
        tags,
        transform: None,
        sprite,
        collider,
        controller,
        events: &[],
        props: &[],
        audio_source: None,
    }
}

/// Resolve um preset pelo nome canônico; `None` = nome desconhecido (E033).
/// Canonical preset names (stable order for editor catalogs/tests).
pub const NAMES: &[&str] = &[
    "player",
    "enemy",
    "npc",
    "wall",
    "brick",
    "bomb",
    "explosion",
    "powerup",
    "exit",
    "static",
    "speaker",
    "empty",
    "relay",
];

pub fn preset(name: &str) -> Option<Preset> {
    let p = match name {
        "player" => Preset {
            props: &[
                ("bombs", 1.0),
                ("range", 2.0),
                ("move", 0.0),
                ("alive", 1.0),
            ],
            events: &["collect", "damage"],
            ..kit(
                &["player"],
                Some("player_idle"),
                Some((math::Fixed::from_int(12), math::Fixed::from_int(12), false)),
                Some("player"),
            )
        },
        "enemy" | "npc" => Preset {
            props: &[("alive", 1.0), ("t", 0.0), ("speed", 1.0)],
            events: &["explosion"],
            ..kit(
                &["enemy"],
                Some("enemy_idle"),
                Some((math::Fixed::from_int(12), math::Fixed::from_int(12), false)),
                Some("enemy"),
            )
        },
        "wall" => kit(
            &["wall"],
            Some("wall"),
            Some((math::Fixed::from_int(14), math::Fixed::from_int(14), true)),
            None,
        ),
        "brick" => kit(
            &["brick"],
            Some("brick"),
            Some((math::Fixed::from_int(14), math::Fixed::from_int(14), true)),
            None,
        ),
        "bomb" => Preset {
            props: &[("timer", 90.0), ("range", 2.0), ("alive", 1.0)],
            ..kit(
                &["bomb"],
                Some("bomb"),
                Some((math::Fixed::from_int(12), math::Fixed::from_int(12), false)),
                Some("bomb"),
            )
        },
        "explosion" => Preset {
            props: &[("ttl", 14.0)],
            ..kit(
                &["explosion"],
                Some("explosion"),
                Some((math::Fixed::from_int(12), math::Fixed::from_int(12), false)),
                Some("explosion"),
            )
        },
        "powerup" => Preset {
            props: &[("kind", 0.0), ("alive", 1.0)],
            ..kit(
                &["powerup"],
                Some("powerup"),
                Some((math::Fixed::from_int(10), math::Fixed::from_int(10), false)),
                Some("powerup"),
            )
        },
        "exit" => kit(
            &["exit"],
            Some("exit"),
            Some((math::Fixed::from_int(12), math::Fixed::from_int(12), false)),
            None,
        ),
        "static" => kit(
            &["static"],
            None,
            Some((math::Fixed::from_int(14), math::Fixed::from_int(14), true)),
            None,
        ),
        "speaker" => Preset {
            audio_source: Some(("speaker", 1.0, "sfx")),
            ..kit(&["speaker"], Some("speaker"), None, None)
        },
        "relay" => kit(&["relay"], None, None, Some("relay")),
        "empty" => kit(&[], None, None, None),
        _ => return None,
    };
    Some(p)
}

/// Aplica defaults do preset; campos explícitos da entidade vencem.
pub(crate) fn merge_entity(entity: &mut crate::scene::SceneEntity, p: &Preset) {
    if entity.tags.is_empty() {
        entity.tags = p.tags.iter().map(|s| s.to_string()).collect();
    }
    if entity.components.transform.is_none() {
        entity.components.transform = p
            .transform
            .map(|(x, y)| crate::scene::SceneTransform { x, y });
    }
    if entity.components.sprite.is_none() {
        entity.components.sprite = p.sprite.map(|asset| crate::scene::SceneSprite {
            asset: asset.to_string(),
        });
    }
    if entity.components.collider.is_none() {
        entity.components.collider =
            p.collider
                .map(|(w, h, solid)| crate::scene::SceneCollider { w, h, solid });
    }
    for (key, value) in p.props {
        entity
            .components
            .props
            .entry(key.to_string())
            .or_insert(ecs::PropValue::Float(*value));
    }
    if entity.controller.is_none() {
        entity.controller = p.controller.map(|module| crate::scene::SceneController {
            module: module.to_string(),
            events: p.events.iter().map(|s| s.to_string()).collect(),
            state: Default::default(),
        });
    }
    if entity.components.audio_source.is_none()
        && let Some((sound, volume, channel)) = p.audio_source
    {
        entity.components.audio_source = Some(crate::scene::SceneAudioSource {
            sound: sound.to_string(),
            volume,
            channel: channel.to_string(),
        });
    }
}
