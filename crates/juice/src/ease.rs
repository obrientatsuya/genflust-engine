pub(crate) fn normalize_ease(ease: &str) -> String {
    match ease {
        "linear" | "in" | "out" | "inout" | "outback" => ease.to_string(),
        _ => "out".into(),
    }
}

pub(crate) fn ease(kind: &str, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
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
            let c1 = 1.70158;
            let c3 = c1 + 1.0;
            1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
        }
        _ => 1.0 - (1.0 - t).powi(2),
    }
}
