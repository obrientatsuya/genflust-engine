//! Small TOML/PropValue rendering and literal parsing helpers shared by the
//! scene editor view, edits and diffs.
pub(crate) fn prop_toml(value: &core::PropValue) -> toml::Value {
    match value {
        core::PropValue::Bool(b) => toml::Value::Boolean(*b),
        core::PropValue::Int(i) => toml::Value::Integer(*i),
        core::PropValue::Float(f) => toml::Value::Float(*f),
        core::PropValue::Str(s) => toml::Value::String(s.clone()),
    }
}

pub(crate) fn render(value: &toml::Value) -> String {
    match value {
        toml::Value::String(s) => s.clone(),
        toml::Value::Integer(i) => i.to_string(),
        toml::Value::Float(f) => {
            if f.fract() == 0.0 {
                format!("{f:.1}")
            } else {
                f.to_string()
            }
        }
        toml::Value::Boolean(b) => b.to_string(),
        toml::Value::Array(a) => {
            let items: Vec<String> = a
                .iter()
                .map(|v| match v {
                    toml::Value::String(s) => s.clone(),
                    other => render(other),
                })
                .collect();
            items.join(",")
        }
        other => other.to_string(),
    }
}

pub(crate) fn parse_literal(raw: &str) -> Option<toml::Value> {
    let raw = raw.trim();
    if raw.eq_ignore_ascii_case("true") {
        return Some(toml::Value::Boolean(true));
    }
    if raw.eq_ignore_ascii_case("false") {
        return Some(toml::Value::Boolean(false));
    }
    if let Ok(i) = raw.parse::<i64>() {
        return Some(toml::Value::Integer(i));
    }
    if let Ok(f) = raw.parse::<f64>()
        && f.is_finite()
    {
        return Some(toml::Value::Float(f));
    }
    if raw.starts_with('[') && raw.ends_with(']') {
        let inner = &raw[1..raw.len() - 1];
        let items: Vec<toml::Value> = inner
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| toml::Value::String(s.trim_matches('"').to_string()))
            .collect();
        return Some(toml::Value::Array(items));
    }
    Some(toml::Value::String(raw.trim_matches('"').to_string()))
}
