//! Codec textual canônico de `StateValue` para snapshots TOML.

use api::EngineError;

use crate::state::{MAX_DEPTH, StateKey, StateValue, bad};

impl StateValue {
    /// Codificação canônica e determinística para o snapshot TOML.
    pub fn encode(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    fn write(&self, out: &mut String) {
        match self {
            Self::Bool(true) => out.push_str("B1;"),
            Self::Bool(false) => out.push_str("B0;"),
            Self::Int(v) => {
                out.push('I');
                out.push_str(&v.to_string());
                out.push(';');
            }
            Self::Float(v) => {
                out.push('F');
                out.push_str(&format!("{:016x};", v.to_bits()));
            }
            Self::Str(v) => {
                out.push('S');
                out.push_str(&v.len().to_string());
                out.push(':');
                out.push_str(v);
            }
            Self::Table(entries) => {
                out.push('T');
                out.push_str(&entries.len().to_string());
                out.push('{');
                for (key, value) in entries {
                    match key {
                        StateKey::Str(s) => {
                            out.push('K');
                            out.push_str(&s.len().to_string());
                            out.push(':');
                            out.push_str(s);
                        }
                        StateKey::Int(i) => {
                            out.push('J');
                            out.push_str(&i.to_string());
                            out.push(';');
                        }
                    }
                    value.write(out);
                }
                out.push('}');
            }
        }
    }

    pub fn decode(text: &str) -> Result<Self, EngineError> {
        let mut parser = Parser {
            bytes: text.as_bytes(),
            pos: 0,
        };
        let value = parser.value(0)?;
        if parser.pos != parser.bytes.len() {
            return Err(bad(
                "estado de controlador com bytes extras",
                "regenere o snapshot",
            ));
        }
        Ok(value)
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn take(&mut self, expected: u8) -> Result<(), EngineError> {
        if self.peek() == Some(expected) {
            self.pos += 1;
            Ok(())
        } else {
            Err(bad("estado de controlador truncado", "regenere o snapshot"))
        }
    }

    fn read_until(&mut self, end: u8) -> Result<&str, EngineError> {
        let start = self.pos;
        while let Some(b) = self.peek() {
            if b == end {
                let s = std::str::from_utf8(&self.bytes[start..self.pos])
                    .map_err(|_| bad("estado de controlador inválido", "regenere o snapshot"))?;
                self.pos += 1;
                return Ok(s);
            }
            self.pos += 1;
        }
        Err(bad("estado de controlador truncado", "regenere o snapshot"))
    }

    fn read_len_prefixed(&mut self, marker: u8) -> Result<String, EngineError> {
        self.take(marker)?;
        let len: usize = self
            .read_until(b':')?
            .parse()
            .map_err(|_| bad("tamanho inválido no estado", "regenere o snapshot"))?;
        let end = self
            .pos
            .checked_add(len)
            .filter(|end| *end <= self.bytes.len())
            .ok_or_else(|| bad("string truncada no estado", "regenere o snapshot"))?;
        let s = String::from_utf8(self.bytes[self.pos..end].to_vec())
            .map_err(|_| bad("string inválida no estado", "regenere o snapshot"))?;
        self.pos = end;
        Ok(s)
    }

    fn key(&mut self) -> Result<StateKey, EngineError> {
        match self.peek() {
            Some(b'K') => Ok(StateKey::Str(self.read_len_prefixed(b'K')?)),
            Some(b'J') => {
                self.pos += 1;
                let raw = self.read_until(b';')?;
                let v = raw
                    .parse()
                    .map_err(|_| bad("chave inteira inválida", "regenere o snapshot"))?;
                Ok(StateKey::Int(v))
            }
            _ => Err(bad("chave inválida no estado", "regenere o snapshot")),
        }
    }

    fn value(&mut self, depth: usize) -> Result<StateValue, EngineError> {
        if depth > MAX_DEPTH {
            return Err(bad(
                "estado profundo/cíclico",
                "evite tabelas cíclicas no controlador",
            ));
        }
        match self.peek() {
            Some(b'B') => {
                self.pos += 1;
                let v = self.peek() == Some(b'1');
                self.take(if v { b'1' } else { b'0' })?;
                self.take(b';')?;
                Ok(StateValue::Bool(v))
            }
            Some(b'I') => {
                self.pos += 1;
                let raw = self.read_until(b';')?;
                let v = raw
                    .parse()
                    .map_err(|_| bad("inteiro inválido no estado", "regenere o snapshot"))?;
                Ok(StateValue::Int(v))
            }
            Some(b'F') => {
                self.pos += 1;
                let raw = self.read_until(b';')?;
                let bits = u64::from_str_radix(raw, 16)
                    .map_err(|_| bad("float inválido no estado", "regenere o snapshot"))?;
                let v = f64::from_bits(bits);
                if !v.is_finite() {
                    return Err(bad("float não finito no estado", "use valores finitos"));
                }
                Ok(StateValue::Float(v))
            }
            Some(b'S') => Ok(StateValue::Str(self.read_len_prefixed(b'S')?)),
            Some(b'T') => {
                self.pos += 1;
                let count: usize = self
                    .read_until(b'{')?
                    .parse()
                    .map_err(|_| bad("tabela inválida no estado", "regenere o snapshot"))?;
                let mut entries = Vec::with_capacity(count.min(4096));
                for _ in 0..count {
                    let key = self.key()?;
                    let value = self.value(depth + 1)?;
                    entries.push((key, value));
                }
                self.take(b'}')?;
                Ok(StateValue::Table(entries))
            }
            _ => Err(bad("valor inválido no estado", "regenere o snapshot")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oversized_lengths_are_errors_not_panics() {
        // Antes: `self.pos + len` estourava (panic em debug, wrap+slice em release).
        assert!(StateValue::decode("S18446744073709551615:x").is_err());
        assert!(StateValue::decode("K18446744073709551615:x").is_err());
        assert!(StateValue::decode("S5:ab").is_err());
        assert_eq!(
            StateValue::decode("S2:ab").unwrap(),
            StateValue::Str("ab".to_string())
        );
    }
}
