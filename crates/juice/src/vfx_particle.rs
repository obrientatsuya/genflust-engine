//! Partículas determinísticas de VFX (ENG-08-01/02): mesma função de spawn e
//! avanço usada pelo preview do editor e pelo runtime `juice.fx`.
use crate::types::Particle;
use crate::vfx_schema::{EmitterSpec, Shape, VfxDoc};

pub const PI: f32 = std::f32::consts::PI;

pub fn hash_unit(seed: u64, a: u64, b: u64, c: u64) -> f32 {
    let mut h = seed ^ 0xcbf2_9ce4_8422_2325;
    for value in [a, b, c] {
        h ^= value.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
        h ^= h >> 29;
    }
    ((h >> 11) as f64 / (1u64 << 53) as f64) as f32
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

pub fn spawn_doc_particle(
    doc: &VfxDoc,
    emitter: &EmitterSpec,
    origin: (f32, f32),
    seed: u64,
    emitter_index: usize,
    emission_index: u32,
    particle_index: u32,
) -> Particle {
    let a = emitter_index as u64;
    let b = u64::from(emission_index) * 131 + u64::from(particle_index);
    let u_angle = hash_unit(seed, a, b, 1);
    let u_speed = hash_unit(seed, a, b, 2);
    let u_life = hash_unit(seed, a, b, 3);
    let u_rot = hash_unit(seed, a, b, 4);
    let u_spin = hash_unit(seed, a, b, 5);
    let u_pos = hash_unit(seed, a, b, 6);
    let dir = emitter.direction.to_radians();
    let angle = match emitter.shape {
        Shape::Radial => u_angle * 2.0 * PI,
        Shape::Circle => u_angle * 2.0 * PI,
        Shape::Cone => dir + (u_angle - 0.5) * emitter.spread.to_radians(),
        Shape::Line | Shape::Point => dir,
    };
    let (mut px, mut py) = origin;
    if emitter.shape == Shape::Circle && emitter.radius > 0.0 {
        let pos_angle = u_pos * 2.0 * PI;
        px += pos_angle.cos() * emitter.radius;
        py += pos_angle.sin() * emitter.radius;
    }
    let speed = lerp(emitter.speed[0], emitter.speed[1], u_speed);
    let life = lerp(emitter.lifetime[0], emitter.lifetime[1], u_life);
    let rotation = lerp(emitter.rotation[0], emitter.rotation[1], u_rot);
    let spin = lerp(emitter.spin[0], emitter.spin[1], u_spin);
    let t0 = 0.0f32;
    let color = doc.gradient.sample(t0);
    let size = doc.curves.size.sample_clamped(t0, 0.1, 16.0);
    let alpha = doc.curves.alpha.sample_clamped(t0, 0.0, 1.0);
    Particle {
        x: px,
        y: py,
        vx: angle.cos() * speed,
        vy: angle.sin() * speed,
        life,
        total: life.max(0.001),
        color,
        kind: doc.name.clone(),
        size,
        alpha,
        rotation,
        spin,
        gravity: emitter.gravity,
        curves: Some(doc.curves.clone()),
        gradient: doc.gradient.colors.clone(),
    }
}

/// Emissão completa de um burst (`emission_index`) ou 1 partícula contínua.
pub fn spawn_emission(
    doc: &VfxDoc,
    emitter_index: usize,
    origin: (f32, f32),
    seed: u64,
    emission_index: u32,
) -> Vec<Particle> {
    let Some(emitter) = doc.emitters.get(emitter_index) else {
        return Vec::new();
    };
    if emitter.continuous && !emitter.burst {
        return vec![spawn_doc_particle(
            doc,
            emitter,
            origin,
            seed,
            emitter_index,
            emission_index,
            0,
        )];
    }
    let count = emitter.count;
    (0..count)
        .map(|i| spawn_doc_particle(doc, emitter, origin, seed, emitter_index, emission_index, i))
        .collect()
}

/// Avança uma partícula com curvas de tamanho/alpha/velocidade e gradiente.
pub fn advance_particle(particle: &mut Particle, dt: f32) {
    if dt <= 0.0 || !dt.is_finite() {
        return;
    }
    let t = if particle.total <= 0.0 {
        1.0
    } else {
        (1.0 - particle.life / particle.total).clamp(0.0, 1.0)
    };
    let (speed_scale, size, alpha, color) = if let Some(curves) = &particle.curves {
        let base = curves.speed.sample(0.0).abs().max(0.05);
        let scale = (curves.speed.sample(t) / base).clamp(0.0, 4.0);
        (
            scale,
            curves.size.sample_clamped(t, 0.1, 16.0),
            curves.alpha.sample_clamped(t, 0.0, 1.0),
            if particle.gradient.is_empty() {
                particle.color
            } else {
                let g = crate::vfx_schema::Gradient {
                    colors: particle.gradient.clone(),
                    policy: Default::default(),
                };
                g.sample(t)
            },
        )
    } else {
        (1.0, particle.size, particle.alpha, particle.color)
    };
    particle.x += particle.vx * speed_scale * dt;
    particle.y += particle.vy * speed_scale * dt;
    particle.vy += particle.gravity * dt;
    particle.rotation += particle.spin * dt;
    particle.size = size;
    particle.alpha = alpha;
    particle.color = color;
    particle.life -= dt;
}
