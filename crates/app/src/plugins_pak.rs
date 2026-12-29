//! Packaged plugin loading (ENG-10-02): manifests and compiled entries come
//! from the .pak; only enabled plugins are loaded.
use std::collections::BTreeMap;
use std::path::PathBuf;

use api::EngineError;
use pak::Pak;

use super::{PluginHost, PluginManifest, resolve_order};

impl PluginHost {
    /// Packaged runtime: manifests and compiled plugin entries come from the
    /// .pak; only enabled plugins are present/loaded (ENG-10-01/02).
    pub fn load_pak(
        pak: &Pak,
        config: &cli::EngineConfig,
        script: &script::ScriptHost,
    ) -> Result<Self, EngineError> {
        let enabled = &config.plugins.enabled;
        let native = crate::native_host::NativePluginHost::load(
            config,
            &crate::project_mount::available_features(),
        )?;
        let mut host = Self {
            native,
            ..Self::default()
        };
        if enabled.is_empty() {
            return Ok(host);
        }
        let mut installed: BTreeMap<String, (PathBuf, PluginManifest)> = BTreeMap::new();
        let mut requested = enabled.clone();
        requested.sort();
        requested.dedup();
        for name in &requested {
            let file = format!("plugins/{name}/plugin.toml");
            if !pak.contains(&file) {
                return Err(EngineError::new(
                    "E094",
                    format!("plugin habilitado nao encontrado no pak: {name}"),
                    format!("reconstrua com engine build ou remova {name} de [plugins] enabled"),
                ));
            }
            let raw = pak.entry(&file)?.to_vec();
            let text = String::from_utf8(raw).map_err(|_| {
                EngineError::new("E174", format!("{file} nao e UTF-8"), "reconstrua o pak")
            })?;
            let manifest: PluginManifest = toml::from_str(&text).map_err(|e| {
                EngineError::new(
                    "E090",
                    format!("plugin.toml invalido em {file}: {e}"),
                    "use schema = 1, name, version, api, [permissions] fs",
                )
            })?;
            validate_pak_manifest(pak, name, &manifest, &file)?;
            installed.insert(
                name.clone(),
                (PathBuf::from(format!("plugins/{name}")), manifest),
            );
        }
        let order = resolve_order(&requested, &installed)?;
        for name in order {
            let Some((_, manifest)) = installed.get(&name) else {
                return Err(EngineError::new(
                    "E094",
                    format!("plugin habilitado nao encontrado no pak: {name}"),
                    format!("reconstrua com engine build incluindo plugins/{name}"),
                ));
            };
            let allow_fs = manifest.permissions.fs == "project";
            let rel = format!("plugins/{name}/{}", manifest.entry);
            if let Err(err) = script.run_plugin_source(&rel, &name, allow_fs) {
                if manifest.optional {
                    host.disabled
                        .push((name, format!("{}: {}", err.code, err.msg)));
                    continue;
                }
                return Err(EngineError::new(
                    "E092",
                    format!("plugin obrigatorio {name} falhou: {}", err.msg),
                    format!(
                        "corrija plugins/{name}/{} ou marque optional = true",
                        manifest.entry
                    ),
                ));
            }
            host.loaded.push(name);
        }
        Ok(host)
    }
}

fn validate_pak_manifest(
    pak: &Pak,
    name: &str,
    manifest: &PluginManifest,
    file: &str,
) -> Result<(), EngineError> {
    if manifest.schema != schema::PLUGIN_SCHEMA {
        return Err(EngineError::new(
            "E091",
            format!("plugin schema {} incompativel", manifest.schema),
            "use schema = 1",
        )
        .at(file, 0));
    }
    if manifest.name != name {
        return Err(EngineError::new(
            "E091",
            format!("plugin name '{}' difere da pasta '{name}'", manifest.name),
            "renomeie a pasta ou ajuste name no plugin.toml",
        )
        .at(file, 0));
    }
    schema::Version::parse(&manifest.version).map_err(|e| {
        EngineError::new("E091", format!("version invalida: {e}"), "use semver x.y.z").at(file, 0)
    })?;
    let req = schema::VersionReq::parse(&manifest.api).map_err(|e| {
        EngineError::new(
            "E091",
            format!("api invalida: {e}"),
            "use ^0.1 ou >=0.1,<0.2",
        )
        .at(file, 0)
    })?;
    if !req.matches(schema::ENGINE_API_VERSION) {
        return Err(EngineError::new(
            "E096",
            format!(
                "plugin {} exige api {} (engine atual {})",
                manifest.name,
                manifest.api,
                schema::ENGINE_API_VERSION
            ),
            "atualize o plugin ou use uma faixa de api compativel",
        )
        .at(file, 0));
    }
    if !matches!(manifest.permissions.fs.as_str(), "none" | "project") {
        return Err(EngineError::new(
            "E091",
            format!("permissao fs invalida: {}", manifest.permissions.fs),
            "use [permissions] fs = \"none\" ou \"project\"",
        )
        .at(file, 0));
    }
    if manifest.entry.contains("..") || manifest.entry.starts_with('/') {
        return Err(EngineError::new(
            "E023",
            format!("entry fora do plugin: {}", manifest.entry),
            "use init.luau ou caminho relativo",
        )
        .at(file, 0));
    }
    let entry = format!("plugins/{name}/{}", manifest.entry);
    if !pak.contains(&entry) {
        return Err(EngineError::new(
            "E091",
            format!("entrada do plugin ausente no pak: {entry}"),
            "reconstrua o pak com engine build",
        )
        .at(file, 0));
    }
    Ok(())
}
