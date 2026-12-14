//! Execução dos comandos da fase 1 (ENGINE_VISION2 §5): `run`, `screenshot`,
//! `check`. Silêncio no sucesso (R13); erro = tabela TOON com
//! `code/file/line/msg/fix`. A composição concreta fica aqui no `app`.

use std::path::{Path, PathBuf};

use api::{EngineError, Formatter, Value};
use cli::{Cli, Command, EngineConfig, errors_value, formatter, report_error};
use core::DEFAULT_SEED;

use crate::{
    Project,
    project::{project_path, validate_world},
};

/// Executa o comando parseado; devolve o exit code (0 ok, 1 erro, 2 uso).
pub fn execute(cli: Cli, root: PathBuf) -> i32 {
    let fmt = formatter(&cli.format);
    if cli.window {
        return match window_mode(cli, &root) {
            Ok(code) => code,
            Err(e) => report_error(&e, fmt.as_ref()),
        };
    }
    match run(cli, &root, fmt.as_ref()) {
        Ok(code) => code,
        Err(e) => report_error(&e, fmt.as_ref()),
    }
}

/// Modo janela (feature `desktop`); sem a feature o build headless responde
/// com correção, nunca abre nada em silêncio (R18).
fn window_mode(cli: Cli, root: &Path) -> Result<i32, EngineError> {
    if !matches!(cli.command, Command::Run) {
        return Err(EngineError::new(
            "E105",
            "--window só é válido com run",
            "use engine run --window (a janela roda até fechar)",
        ));
    }
    #[cfg(feature = "desktop")]
    {
        let project = Project::build(root, cli.seed)?;
        let options = window::WindowOptions {
            vsync: cli.vsync,
            stats: cli.stats,
            max_frames: cli.frames_set.then_some(cli.frames),
            ..window::WindowOptions::default()
        };
        window::desktop::run_with(Box::new(project), "Genflust", options)?;
        Ok(0)
    }
    #[cfg(not(feature = "desktop"))]
    {
        let _ = (cli, root);
        Err(EngineError::new(
            "E105",
            "engine compilado sem backend de janela",
            "rode cargo run -p app --features desktop -- run --window",
        ))
    }
}

fn run(cli: Cli, root: &Path, fmt: &dyn Formatter) -> Result<i32, EngineError> {
    match cli.command {
        Command::Check => check(root, fmt),
        Command::Run | Command::Screenshot => {
            let mut project = Project::build(root, cli.seed)?;
            project.run_frames(cli.frames)?;
            if matches!(cli.command, Command::Screenshot) {
                project.save_png(&cli.out)?;
            }
            Ok(0)
        }
    }
}

/// `engine check`: config + cena + script + assets; falta de arte é aviso,
/// nunca erro (placeholders são primeira classe, §4.8).
fn check(root: &Path, fmt: &dyn Formatter) -> Result<i32, EngineError> {
    let mut errors: Vec<EngineError> = Vec::new();
    let mut missing: Vec<String> = Vec::new();

    // 1) Assets: agrega TODOS os erros por arquivo (o runtime falha no
    //    primeiro; aqui o diagnóstico é completo — ENG-01-17-S02).
    errors.extend(asset_errors(root));

    // 2) Config, cena e script usam o mesmo carregador/validador do runtime (R15).
    let mut script_failed = false;
    match Project::build(root, DEFAULT_SEED) {
        Ok(project) => {
            errors.extend(validate_world(&project.world.lock().expect("poisoned")));
            missing = missing_assets(&project);
        }
        // E100 já foi agregado acima (todos, não só o primeiro) — evita duplicar.
        Err(e) if e.code == "E050" => {
            script_failed = true;
            errors.push(e);
        }
        Err(e) if e.code != "E100" => errors.push(e),
        Err(_) => {}
    }

    // 3) Typecheck estático só quando a sintaxe/compilação já passou; evita
    //    duplicar o mesmo erro de sintaxe em E050 + E052 (#83).
    if !script_failed {
        errors.extend(crate::analyze::type_errors(root));
    }

    if !errors.is_empty() {
        let rows = errors
            .iter()
            .map(|e| {
                vec![
                    Value::s(e.code),
                    Value::s(&e.file),
                    Value::i(e.line as i64),
                    Value::s(&e.msg),
                    Value::s(&e.fix),
                ]
            })
            .collect();
        // Erros vão para stderr (R13); avisos e "ok" ficam no stdout.
        eprint!("{}", fmt.format("errors", &errors_value(rows)));
        return Ok(1);
    }

    if !missing.is_empty() {
        missing.sort();
        missing.dedup();
        let rows = missing.into_iter().map(|n| vec![Value::s(n)]).collect();
        print!(
            "{}",
            fmt.format("missing_assets", &Value::table(vec!["name".into()], rows))
        );
    }
    println!("check: ok");
    Ok(0)
}

/// Todos os erros de arquivo em `assets/` (não para no primeiro) — R18: o
/// diagnóstico nunca esconde problemas além do primeiro (T1).
fn asset_errors(root: &Path) -> Vec<EngineError> {
    let assets_dir = root.join("assets");
    if !assets_dir.is_dir() {
        return Vec::new();
    }
    let palette = EngineConfig::load(root)
        .ok()
        .and_then(|c| c.palette)
        .and_then(|p| project_path(root, &p).ok())
        .and_then(|p| gfx::Palette::load(&p).ok())
        .unwrap_or_default();
    let mut registry = assets::Registry::new();
    match registry.load_dir(&assets_dir, &palette) {
        Ok(file_errors) => file_errors,
        Err(e) => vec![e],
    }
}

/// Nomes de sprite da cena sem arte (viram placeholder, §4.8).
fn missing_assets(project: &Project) -> Vec<String> {
    let registry = project.registry.lock().expect("poisoned");
    let world = project.world.lock().expect("poisoned");
    world
        .active()
        .into_iter()
        .filter_map(|e| world.sprite(e).ok())
        .filter(|s| registry.resolve(&s.asset).is_none())
        .map(|s| s.asset.clone())
        .collect()
}
