//! Curvas de vida e easing compartilhados entre editor, preview e runtime
//! (ENG-08-02/03): keyframes com tangentes, sem tempo duplicado e sem NaN.
use api::EngineError;
use serde::{Deserialize, Serialize};

pub const SUPPORTED_EASINGS: &[&str] = &["linear", "in", "out", "inout", "outback"];

/// Easing nomeado usado por tweens e curvas; desconhecido cai em "out".
pub fn ease_value(kind: &str, t: f32) -> f32 {
    let t = if t.is_finite() {
        t.clamp(0.0, 1.0)
    } else {
        0.0
    };
    match kind {
        "linear" => t,
        "in" => t * t,
        "inout" => {
            if t < 0.5 {
                2.0 * t * t
            } else {
                1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
            }
        }
        "outback" => {
            const C1: f32 = 1.70158;
            const C3: f32 = C1 + 1.0;
            1.0 + C3 * (t - 1.0).powi(3) + C1 * (t - 1.0).powi(2)
        }
        _ => 1.0 - (1.0 - t) * (1.0 - t),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Keyframe {
    pub t: f32,
    pub value: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tangent_in: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tangent_out: Option<f32>,
}

impl Keyframe {
    pub fn new(t: f32, value: f32) -> Self {
        Self {
            t,
            value,
            tangent_in: None,
            tangent_out: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Curve {
    #[serde(default)]
    pub keys: Vec<Keyframe>,
}

impl Curve {
    pub fn constant(value: f32) -> Self {
        Self {
            keys: vec![Keyframe::new(0.0, value)],
        }
    }

    pub fn linear(from: f32, to: f32) -> Self {
        Self {
            keys: vec![Keyframe::new(0.0, from), Keyframe::new(1.0, to)],
        }
    }

    pub fn is_default(&self) -> bool {
        self.keys.is_empty()
    }

    /// Validação única (editor + CLI/check): tempos estritamente crescentes em
    /// 0..=1, valores dentro da faixa da propriedade, tangentes finitas.
    pub fn validate(&self, property: &str, min: f32, max: f32) -> Result<(), EngineError> {
        if self.keys.is_empty() {
            return Err(invalid(format!("curva '{property}' sem keyframes")));
        }
        let mut last: Option<f32> = None;
        for key in &self.keys {
            if !key.t.is_finite() || !key.value.is_finite() || key.t < 0.0 || key.t > 1.0 {
                return Err(invalid(format!(
                    "curva '{property}': keyframe inválido (t={}, value={})",
                    key.t, key.value
                )));
            }
            if let Some(prev) = last
                && key.t <= prev + 1e-6
            {
                return Err(invalid(format!(
                    "curva '{property}': tempo duplicado/fora de ordem em t={}",
                    key.t
                )));
            }
            if key.value < min || key.value > max {
                return Err(invalid(format!(
                    "curva '{property}': valor {} fora de {min}..={max}",
                    key.value
                )));
            }
            for tangent in [key.tangent_in, key.tangent_out].into_iter().flatten() {
                if !tangent.is_finite() {
                    return Err(invalid(format!(
                        "curva '{property}': tangente não finita em t={}",
                        key.t
                    )));
                }
            }
            last = Some(key.t);
        }
        Ok(())
    }

    /// Amostra determinística; clamp fora dos extremos; tempo duplicado (se
    /// vier de TOML externo) nunca divide por zero.
    pub fn sample(&self, t: f32) -> f32 {
        if self.keys.is_empty() {
            return 1.0;
        }
        let t = if t.is_finite() {
            t.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let first = &self.keys[0];
        if t <= first.t {
            return first.value;
        }
        let last = &self.keys[self.keys.len() - 1];
        if t >= last.t {
            return last.value;
        }
        for pair in self.keys.windows(2) {
            let a = &pair[0];
            let b = &pair[1];
            if t >= a.t && t <= b.t {
                let dt = b.t - a.t;
                if dt <= 1e-6 || !dt.is_finite() {
                    return b.value;
                }
                let u = (t - a.t) / dt;
                let secant = (b.value - a.value) / dt;
                let m0 = a.tangent_out.unwrap_or(secant);
                let m1 = b.tangent_in.unwrap_or(secant);
                let u2 = u * u;
                let u3 = u2 * u;
                let h00 = 2.0 * u3 - 3.0 * u2 + 1.0;
                let h10 = u3 - 2.0 * u2 + u;
                let h01 = -2.0 * u3 + 3.0 * u2;
                let h11 = u3 - u2;
                return h00 * a.value + h10 * dt * m0 + h01 * b.value + h11 * dt * m1;
            }
        }
        last.value
    }

    pub fn sample_clamped(&self, t: f32, min: f32, max: f32) -> f32 {
        self.sample(t).clamp(min, max)
    }

    /// Regra explícita para tempo duplicado: substitui o valor da chave no
    /// mesmo t (retorna `true`); não cria keyframes duplicados.
    pub fn set_key(
        &mut self,
        t: f32,
        value: f32,
        tangent_in: Option<f32>,
        tangent_out: Option<f32>,
    ) -> Result<bool, EngineError> {
        if !t.is_finite() || !(0.0..=1.0).contains(&t) || !value.is_finite() {
            return Err(invalid(format!("keyframe inválido em t={t}")));
        }
        for tangent in [tangent_in, tangent_out].into_iter().flatten() {
            if !tangent.is_finite() {
                return Err(invalid("tangente de keyframe não finita"));
            }
        }
        if let Some(existing) = self.keys.iter_mut().find(|k| (k.t - t).abs() < 1e-6) {
            existing.value = value;
            existing.tangent_in = tangent_in;
            existing.tangent_out = tangent_out;
            return Ok(true);
        }
        self.keys.push(Keyframe {
            t,
            value,
            tangent_in,
            tangent_out,
        });
        self.keys
            .sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
        Ok(false)
    }

    /// Move uma chave; colidir com outro tempo é recusado (E160) em vez de
    /// gerar divisão inválida.
    pub fn move_key(
        &mut self,
        index: usize,
        new_t: f32,
        new_value: f32,
    ) -> Result<(), EngineError> {
        if index >= self.keys.len() {
            return Err(invalid(format!("keyframe {index} não existe")));
        }
        if !new_t.is_finite() || !(0.0..=1.0).contains(&new_t) || !new_value.is_finite() {
            return Err(invalid(format!("keyframe inválido em t={new_t}")));
        }
        if self
            .keys
            .iter()
            .enumerate()
            .any(|(i, key)| i != index && (key.t - new_t).abs() < 1e-6)
        {
            return Err(invalid(format!("tempo duplicado em t={new_t}")));
        }
        self.keys[index].t = new_t;
        self.keys[index].value = new_value;
        self.keys
            .sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
        Ok(())
    }

    pub fn remove_key(&mut self, index: usize) -> Result<(), EngineError> {
        if index >= self.keys.len() || self.keys.len() <= 1 {
            return Err(invalid("curva precisa de ao menos um keyframe"));
        }
        self.keys.remove(index);
        Ok(())
    }

    /// Extremos observados na amostragem (para preview mostrar clipping).
    pub fn sampled_bounds(&self, steps: usize) -> (f32, f32) {
        let steps = steps.max(1);
        let mut min = f32::INFINITY;
        let mut max = f32::NEG_INFINITY;
        for i in 0..=steps {
            let value = self.sample(i as f32 / steps as f32);
            min = min.min(value);
            max = max.max(value);
        }
        (min, max)
    }
}

fn invalid(msg: impl Into<String>) -> EngineError {
    EngineError::new(
        "E160",
        format!("VFX inválido: {}", msg.into()),
        "use keyframes em 0..=1 com tempos estritamente crescentes e valores nas faixas",
    )
}
