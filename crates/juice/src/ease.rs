pub(crate) fn normalize_ease(ease: &str) -> String {
    match ease {
        "linear" | "in" | "out" | "inout" | "outback" => ease.to_string(),
        _ => "out".into(),
    }
}

pub fn normalize_ease_pub(ease: &str) -> String {
    normalize_ease(ease)
}
