//! Diagnóstico de áudio preparado (§4.13/ENG-04-11-S04): o MVP ainda não
//! tem backend de áudio; `why no-sound` explica a capacidade ausente,
//! registros e causas clássicas (volume 0/canal cheio) sem tocar simulação.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use cli::EngineConfig;

use crate::why::Cause;

#[derive(Debug, Default)]
pub struct DeclaredNames {
    pub all: Vec<String>,
    pub emitted_events: Vec<String>,
    pub messages: Vec<String>,
}

/// Extrai nomes declarados em cena/controllers (para sugestões e why).
pub fn extract_names(root: &Path) -> DeclaredNames {
    let mut all = BTreeSet::new();
    let mut emitted_events = BTreeSet::new();
    let mut messages = BTreeSet::new();
    let mut files = Vec::new();
    files.push(root.join("main.luau"));
    collect_luau(&root.join("controllers"), &mut files);
    if let Ok(dir) = std::fs::read_dir(root.join("scenes")) {
        let mut scenes: Vec<PathBuf> = dir.flatten().map(|e| e.path()).collect();
        scenes.sort();
        for path in scenes {
            if let Ok(text) = std::fs::read_to_string(&path) {
                for line in text.lines() {
                    if let Some(rest) = line.trim().strip_prefix("module = \"")
                        && let Some(name) = rest.strip_suffix('"')
                    {
                        all.insert(name.to_string());
                    }
                }
            }
        }
    }
    for path in files {
        if let Ok(text) = std::fs::read_to_string(&path) {
            for line in text.lines() {
                extract_line(line, &mut all, &mut emitted_events, &mut messages);
            }
        }
    }
    DeclaredNames {
        all: {
            let mut v: Vec<String> = all.into_iter().collect();
            v.extend(emitted_events.iter().cloned());
            v.extend(messages.iter().cloned());
            v.sort();
            v.dedup();
            v
        },
        emitted_events: emitted_events.into_iter().collect(),
        messages: messages.into_iter().collect(),
    }
}

fn extract_line(
    line: &str,
    all: &mut BTreeSet<String>,
    emitted: &mut BTreeSet<String>,
    messages: &mut BTreeSet<String>,
) {
    let trimmed = line.trim();
    if let Some(rest) = trimmed.find("evt.emit(").map(|i| &trimmed[i + 9..])
        && let Some(name) = first_string(rest)
    {
        emitted.insert(name.clone());
        all.insert(name);
    }
    if let Some(rest) = trimmed.find("msg.send(").map(|i| &trimmed[i + 9..])
        && let Some(after) = rest.find(',').map(|i| &rest[i + 1..])
        && let Some(name) = first_string(after)
    {
        messages.insert(name.clone());
        all.insert(name);
    }
    if let Some(rest) = trimmed.strip_prefix("function ")
        && let Some(name) = rest.split('(').next()
    {
        let name = name.trim();
        if !name.is_empty() && !name.contains('.') {
            all.insert(name.to_string());
        }
    }
}

fn first_string(text: &str) -> Option<String> {
    let text = text.trim_start();
    let quote = text.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let rest = &text[1..];
    let end = rest.find(quote)?;
    Some(rest[..end].to_string())
}

fn collect_luau(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = read.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect_luau(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("luau") {
            out.push(path);
        }
    }
}

pub fn audio_causes(root: &Path) -> Vec<Cause> {
    let mut causes = Vec::new();
    let config = EngineConfig::load(root).ok();
    let requested = config
        .as_ref()
        .is_some_and(|c| c.features.iter().any(|f| f == "audio"));
    causes.push(if requested {
        Cause::new(
            "capacidade audio ativa com Mixer em memória",
            "snd.play está disponível; o backend de dispositivo ainda é opcional",
            "se não ouvir, confira volume/canal e o backend de áudio da distribuição",
        )
    } else {
        Cause::new(
            "capacidade audio ausente no projeto",
            "AudioSink existe e o binding snd.play só instala com a capacidade",
            "adicione features = [\"audio\"] no engine.toml ou remova chamadas snd.play",
        )
    });
    let declared = extract_names(root);
    let sound_refs = scan_sound_calls(root);
    for name in &sound_refs {
        if !declared.all.contains(name) {
            causes.push(Cause::new(
                format!("som não registrado: '{name}'"),
                format!("snd.play(\"{name}\") citado sem registro em assets/"),
                format!("registre o asset de áudio '{name}' ou corrija o nome em snd.play"),
            ));
        }
    }
    if sound_refs.is_empty() {
        causes.push(Cause::new(
            "nenhuma chamada de som encontrada no projeto",
            "scripts não chamam snd.play",
            "depois da fase 6, chame snd.play(\"nome\") em update()/evento",
        ));
    }
    causes.push(Cause::new(
        "causas clássicas: volume 0, mixer mutado/canal cheio e asset de som ausente",
        "snd.play valida nome/volume entre 0.0 e 1.0",
        "confira volume/canal e registre o asset de áudio usado em snd.play",
    ));
    causes
}

fn scan_sound_calls(root: &Path) -> Vec<String> {
    let mut files = vec![root.join("main.luau")];
    collect_luau(&root.join("controllers"), &mut files);
    let mut names = BTreeSet::new();
    for path in files {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let mut rest = text.as_str();
        while let Some(pos) = rest.find("snd.play(") {
            let after = &rest[pos + "snd.play(".len()..];
            if let Some(name) = first_string(after) {
                names.insert(name);
            }
            // O prefixo consumido ja garante progresso; fatiar `after[1..]`
            // quebrava em fim de arquivo e em caractere multibyte.
            rest = after;
        }
    }
    names.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_sound_calls_handles_truncated_call_and_multibyte_after_prefix() {
        let dir = std::env::temp_dir().join(format!("genflust-why-audio-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("controllers")).unwrap();
        // Chamada truncada no fim do arquivo (sem fechar o parêntese).
        std::fs::write(dir.join("controllers/a.luau"), "snd.play(").unwrap();
        // Caractere multibyte logo após o prefixo, seguido de chamada válida.
        std::fs::write(
            dir.join("controllers/b.luau"),
            "snd.play(é) snd.play(\"coin\")",
        )
        .unwrap();
        std::fs::write(dir.join("controllers/c.luau"), "snd.play(\"hit\")").unwrap();
        let names = scan_sound_calls(&dir);
        assert_eq!(names, vec!["coin".to_string(), "hit".to_string()]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
