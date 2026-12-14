//! Versões e faixas compatíveis (§3.5/§4.15): usadas por plugins, registry e
//! evolução de schema. Sem dependência externa; parser estrito e determinístico.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u16,
    pub minor: u16,
    pub patch: u16,
}

impl Version {
    pub const fn new(major: u16, minor: u16, patch: u16) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let mut parts = text.trim().split('.');
        let major = parse_part(parts.next(), "major", text)?;
        let minor = parse_part(parts.next(), "minor", text)?;
        let patch = parts
            .next()
            .map(|p| parse_part(Some(p), "patch", text))
            .transpose()?
            .unwrap_or(0);
        if parts.next().is_some() {
            return Err(format!("versão inválida: {text} (use x.y ou x.y.z)"));
        }
        Ok(Self {
            major,
            minor,
            patch,
        })
    }
}

fn parse_part(part: Option<&str>, what: &str, full: &str) -> Result<u16, String> {
    let Some(part) = part else {
        return Err(format!("versão inválida: {full} (falta {what})"));
    };
    part.parse::<u16>()
        .map_err(|_| format!("versão inválida: {full} ({what} não é número)"))
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Uma comparação simples (`>=0.1`, `<0.2`, `^0.1`, `0.1`, `*`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Comparator {
    Any,
    Exact(Version),
    Caret(Version),
    Ge(Version),
    Gt(Version),
    Le(Version),
    Lt(Version),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionReq {
    pub raw: String,
    pub parts: Vec<Comparator>,
}

impl VersionReq {
    pub fn parse(text: &str) -> Result<Self, String> {
        let raw = text.trim().to_string();
        if raw.is_empty() {
            return Err("faixa de versão vazia (use ^0.1, >=0.1,<0.2 ou *)".into());
        }
        if raw == "*" {
            return Ok(Self {
                raw,
                parts: vec![Comparator::Any],
            });
        }
        let mut parts = Vec::new();
        for piece in raw.split(',') {
            parts.push(parse_comparator(piece.trim())?);
        }
        Ok(Self { raw, parts })
    }

    pub fn matches(&self, version: Version) -> bool {
        self.parts.iter().all(|part| match part {
            Comparator::Any => true,
            Comparator::Exact(v) => version == *v,
            Comparator::Caret(v) => {
                if v.major > 0 {
                    version.major == v.major && version >= *v
                } else {
                    version.major == 0 && version.minor == v.minor && version >= *v
                }
            }
            Comparator::Ge(v) => version >= *v,
            Comparator::Gt(v) => version > *v,
            Comparator::Le(v) => version <= *v,
            Comparator::Lt(v) => version < *v,
        })
    }
}

fn parse_comparator(text: &str) -> Result<Comparator, String> {
    let (op, body) = if let Some(rest) = text.strip_prefix(">=") {
        ("ge", rest)
    } else if let Some(rest) = text.strip_prefix("<=") {
        ("le", rest)
    } else if let Some(rest) = text.strip_prefix('>') {
        ("gt", rest)
    } else if let Some(rest) = text.strip_prefix('<') {
        ("lt", rest)
    } else if let Some(rest) = text.strip_prefix('^') {
        ("caret", rest)
    } else {
        ("exact", text)
    };
    let v = Version::parse(body.trim())?;
    Ok(match op {
        "ge" => Comparator::Ge(v),
        "le" => Comparator::Le(v),
        "gt" => Comparator::Gt(v),
        "lt" => Comparator::Lt(v),
        "caret" => Comparator::Caret(v),
        _ => Comparator::Exact(v),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_compares_versions() {
        let v = Version::parse("0.1.2").unwrap();
        assert_eq!(v, Version::new(0, 1, 2));
        assert!(Version::parse("1").is_err());
        assert!(Version::parse("a.b").is_err());
    }

    #[test]
    fn caret_and_ranges_match() {
        let caret = VersionReq::parse("^0.1").unwrap();
        assert!(caret.matches(Version::new(0, 1, 0)));
        assert!(caret.matches(Version::new(0, 1, 9)));
        assert!(!caret.matches(Version::new(0, 2, 0)));
        let range = VersionReq::parse(">=0.1,<0.2").unwrap();
        assert!(range.matches(Version::new(0, 1, 5)));
        assert!(!range.matches(Version::new(0, 2, 0)));
        assert!(
            VersionReq::parse("*")
                .unwrap()
                .matches(Version::new(9, 0, 0))
        );
        assert!(VersionReq::parse("").is_err());
    }
}
