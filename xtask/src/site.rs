//! `cargo xtask site [--out DIR]` (ENG-10-07): deterministic static site with
//! quickstart/thesis/limits/CLI/art policy, schema-generated API reference,
//! agent benchmark results and release download checksums when present.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use schema::SchemaRegistry;

pub fn run(root: &Path, args: &[String]) -> ExitCode {
    let mut out = root.join("site");
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--out" {
            i += 1;
            let Some(v) = args.get(i) else {
                eprintln!("site: --out exige um diretório");
                return ExitCode::from(1);
            };
            out = PathBuf::from(v);
            if !out.is_absolute() {
                out = root.join(out);
            }
        } else {
            eprintln!("site: argumento desconhecido: {}", args[i]);
            return ExitCode::from(1);
        }
        i += 1;
    }
    if let Err(e) = write_site(root, &out) {
        eprintln!("site: falhou: {e}");
        return ExitCode::from(1);
    }
    println!("site: ok {}", out.display());
    ExitCode::SUCCESS
}

fn write_site(root: &Path, out: &Path) -> std::io::Result<()> {
    fs::create_dir_all(out.join("docs"))?;
    let index = index_html();
    fs::write(out.join("index.html"), index)?;
    let registry = SchemaRegistry::builtin();
    fs::write(
        out.join("docs/api.md"),
        schema::emit::docs_markdown(&registry),
    )?;
    let d = schema::emit::d_luau(&registry);
    fs::write(out.join("docs/engine.d.luau"), d)?;
    let bench = fs::read_to_string(root.join("docs/agent-bench.md")).unwrap_or_else(|_| {
        "# Agent benchmark\n\nrode `cargo xtask agent-bench --out docs/agent-bench.md`.\n".into()
    });
    fs::write(out.join("docs/agent-bench.md"), bench)?;
    let downloads = downloads_md(root);
    fs::write(out.join("docs/downloads.md"), downloads)?;
    let api_html = markdown_page("API Genflust (gerada do schema)", "docs/api.md");
    fs::write(out.join("docs/api.html"), api_html)?;
    Ok(())
}

fn index_html() -> String {
    r#"<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Genflust Engine</title>
<style>
body{{font-family:system-ui,sans-serif;max-width:860px;margin:2rem auto;padding:0 1rem;line-height:1.55;color:#132a46;background:#edf2f5}}
h1,h2{{font-family:Bahnschrift,system-ui,sans-serif;letter-spacing:.02em}}
code,pre{{font-family:ui-monospace,monospace;background:#e2e9ee;padding:.1rem .3rem}}
pre{{padding:.8rem;overflow:auto}}a{{color:#c84516}}header{{border-bottom:2px solid #132a46}}
table{{border-collapse:collapse;width:100%}}td,th{{border:1px solid #b8c6d2;padding:.35rem;text-align:left}}
</style></head><body>
<header><h1>Genflust Engine</h1>
<p>Rust core + Luau scripting. Pixel art 2D. Open source, modular, CLI-first e agent-first.</p></header>
<main>
<h2>Tese</h2>
<ul>
<li><strong>Rápido por design, provado por medição:</strong> framebuffer indexado, raster software determinístico, ECS/SoA, ponto fixo Q16.16, dispatch SIMD baseline+AVX2 em runtime.</li>
<li><strong>Luau decide, Rust executa:</strong> API pequena (~60 funções), sandbox strict, sistemas Rust em lote, mensagens/eventos no próximo tick.</li>
<li><strong>CLI é a verdade:</strong> todo recurso funciona sem janela; GUI/MCP são wrappers do mesmo core. Saída TOON determinística e orçada em tokens.</li>
<li><strong>Arte é humana:</strong> PNG + TOML são a fonte; agente usa nomes/placeholders e registra <code>ART_TODO.md</code>, nunca gera arte final.</li>
<li><strong>Distribuição:</strong> <code>engine build</code> deriva bytecode Luau + atlas + metadados binários em <code>.pak</code> com mmap, carga preguiçosa e checksums; fontes nunca são substituídas.</li>
</ul>
<h2>Quickstart</h2>
<pre>engine new meu_jogo --template platformer
cd meu_jogo
engine cycle
engine screenshot --frames 30 --out out/shot.png
engine build --target linux --profile release
# copie out/build/meu_jogo/game.pak + engine para um diretório limpo:
engine run --frames 60
engine test
engine run --frames 60 --out out/in.toon --record
engine replay out/in.toon</pre>
<h2>Limites declarados</h2>
<ul>
<li>Runtime headless em Linux/Windows x86_64; janela desktop é feature opcional; editores GPUI são feature/binário separado.</li>
<li>Editor de cenas cobre entidades/componentes/relações/mensagens; tilemaps, state machines e diálogos continuam via TOML/CLI/editores plugáveis <code>EditorTool</code>.</li>
<li>PGO fica opt-in/fora do padrão até medição self-hosted representativa; baseline+AVX2 tem fallback escalar obrigatório.</li>
<li>MP4 depende de ffmpeg externo; GIF é encoder nativo determinístico.</li>
<li>Licença MIT; ferramentas de terceiros redistribuídas mantêm seus avisos (<code>docs/licencas.md</code>).</li>
</ul>
<h2>Documentação</h2>
<ul>
<li><a href="docs/api.html">Referência da API</a> (<a href="docs/api.md">markdown</a>, <a href="docs/engine.d.luau">tipos Luau</a>) — gerada do schema Rust.</li>
<li><a href="docs/agent-bench.md">Benchmark de agentes</a> — reproduzível por <code>cargo xtask agent-bench</code>.</li>
<li><a href="docs/downloads.md">Downloads, checksums e instalação</a> — pacotes reproduzíveis por plataforma.</li>
</ul>
<h2>CLI</h2>
<pre>engine check | cycle | test | run | replay | state | log | profile | bench
engine screenshot | filmstrip | ascii | record | diff
engine docs | examples | search | api | map | status | resume
engine live | mcp | edit sprite|vfx|scene | build [--target linux|windows] [--profile dev|release]
engine new | scaffold | plugin | assets | art todo | snapshot | rewind | playtest | why</pre>
<p>Erros têm <code>code</code> estável, <code>file</code>, <code>line</code>, <code>msg</code>, <code>fix</code>; sucesso é silencioso.</p>
</main></body></html>
"#
    .to_string()
}

fn markdown_page(title: &str, body_file: &str) -> String {
    format!(
        "<!doctype html><html lang=\"pt-BR\"><head><meta charset=\"utf-8\"><title>{title}</title></head><body><h1>{title}</h1><p>Arquivo markdown: <a href=\"{body_file}\">{body_file}</a></p><pre>Veja o markdown gerado deterministicamente ao lado.</pre></body></html>\n"
    )
}

fn downloads_md(root: &Path) -> String {
    let mut out = String::from("# Downloads e checksums\n\n");
    out.push_str("Pacotes de release são gerados por `cargo xtask release --verify` em cada plataforma (Linux x86_64 e Windows x86_64) e trazem `checksums.sha256`, `provenance.toon` e o binário `engine`/`engine.exe`.\n\n");
    let rel = root.join("out/release");
    let mut dirs = Vec::new();
    if let Ok(entries) = fs::read_dir(&rel) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir()
                && let Ok(lines) = fs::read_to_string(path.join("checksums.sha256"))
            {
                dirs.push((path, lines));
            }
        }
    }
    dirs.sort_by(|a, b| a.0.cmp(&b.0));
    if dirs.is_empty() {
        out.push_str("Nenhum pacote local em `out/release/` ainda. Rode `cargo xtask release --verify` na plataforma alvo ou baixe o artifact do workflow `Release`.\n\n");
        out.push_str("Instalação limpa:\n\n```bash\n# baixe genflust-<versão>-<linux|windows>/ e verifique checksums\nsha256sum -c checksums.sha256   # ou PowerShell Get-FileHash\nengine.exe build                 # no projeto fonte\ngenflust-<versão>-<plataforma>/engine.exe run --frames 60   # na pasta com game.pak\n```\n");
        return out;
    }
    out.push_str("Pacotes disponíveis neste build:\n\n");
    for (path, checksums) in dirs {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("?");
        out.push_str(&format!("## {name}\n\n```text\n{checksums}```\n\n"));
    }
    out
}
