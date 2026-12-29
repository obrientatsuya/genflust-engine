# Genflust Engine

**Engine 2D de pixel art com agentes em primeiro lugar.** Núcleo em Rust, scripts em Luau, renderer por software determinístico e uma única CLI que faz tudo.

[![CI](https://github.com/obrientatsuya/genflust-engine/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/obrientatsuya/genflust-engine/actions/workflows/ci.yml)
[![Licença: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust 1.99.1](https://img.shields.io/badge/rust-1.99.1-orange.svg)](rust-toolchain.toml)
[![Versão 0.1.0](https://img.shields.io/badge/version-0.1.0-informational.svg)](CHANGELOG.md)

[English](README.md) · Português (Brasil)

---

A Genflust existe para um ciclo só: um agente de IA (ou uma pessoa no teclado) edita um
projeto de texto pequeno, roda um comando e recebe de volta um resultado determinístico
que consegue verificar e corrigir — sem adivinhar e sem encher a janela de contexto. Um
jogo é uma pasta: `main.luau`, `engine.toml`, cenas e controladores em TOML, sprites PNG e
seus sidecars TOML. Toda capacidade é um comando de CLI; as janelas nativas (Live View e
editores de sprite, VFX e cena) e o servidor MCP chamam o mesmo núcleo.

- **CLI em primeiro lugar.** `engine` faz tudo headless. Janela, editores e MCP são
  invólucros opcionais sobre os mesmos comandos.
- **Feita para agentes.** Saída em TOON por padrão (JSON sob pedido), `--budget` por
  comando, silêncio no sucesso, erros estruturados com campo `fix` e comandos de contexto
  (`cycle`, `why`, `map`, `status`, `resume`, `docs`, `search`).
- **Determinística.** Tick fixo de 60 Hz, RNG semeado, matemática em ponto fixo Q16.16 e
  golden hashes conferidos no Linux e no Windows. Mesma seed, mesma entrada, mesmo hash
  de framebuffer.
- **Rust executa, Luau decide.** Simulação, render, input, assets, física e áudio vivem
  em Rust; regras de jogo, controladores e UI vivem em Luau com sandbox e typecheck
  estático.
- **Núcleo pequeno, capacidades opcionais.** Traits de contrato em `api`, composition
  root em `app` e features opcionais para janela, áudio, juice/VFX, física, netcode,
  editores, MCP e Live View.
- **Pixel art perto do texto.** Paleta indexada, 320×180 por padrão (ambos configuráveis),
  escala inteira, assets em PNG + TOML e diffs legíveis.

## Início rápido

Pré-requisitos: Rust 1.99.1 (fixado em `rust-toolchain.toml`) e um compilador C++ (o Luau
vendorizado compila em C++). Linux e Windows x86_64 são suportados; o setup completo
está em [docs/ambiente.md](docs/ambiente.md).

```bash
git clone https://github.com/obrientatsuya/genflust-engine.git
cd genflust-engine
cargo install --path crates/app --locked     # instala o `engine`

engine new meu-jogo --template platformer    # projeto + AGENTS.md + llms.txt + tipos Luau
cd meu-jogo
engine check                                 # typecheck estático + lint + validação
engine cycle --frames 120                    # check + run + verificação em uma chamada
engine screenshot --out out/frame.png        # PNG determinístico de um frame
```

Sem instalar? Compile no checkout da engine com `cargo build -p app --release` e chame
`target/release/engine` direto. Os comandos sempre rodam dentro da pasta do projeto.

## Olá, Genflust

O `engine new` cria um projeto pequeno:

```
meu-jogo/
  main.luau            # callbacks load() / update(dt) / draw()
  engine.toml          # nome, resolução, paleta, mapa de input, plugins
  AGENTS.md, llms.txt  # contexto para agentes dentro do projeto
  assets/              # sprites PNG (+ sidecar .toml opcional)
  scenes/              # cenas TOML: entidades, componentes, relações
  controllers/         # controladores Luau: load / update / on_message / on_event / unload
  types/engine.d.luau  # tipos da API gerados do schema (fonte única)
  .luaurc, luau-lsp.json, .vscode/   # setup de editor/LSP gerado pelo `engine new`
  tests/               # testes Luau opcionais rodados por `engine test`
  ART_TODO.md          # arte pendente (também: engine art todo)
```

O programa é Luau puro; a engine chama `load()`, `update(dt)` e `draw()`:

```luau
--!strict
local px = 0.0

function load()
  ent.new("spark", 10, 10)
end

function update(dt)
  px = px + (rnd(3) - 1.0) -- semeado, determinístico
end

function draw()
  gfx.clear(0)
  gfx.rectb(0, 0, 320, 180, 7)
  gfx.spr("player_idle", 48, 48)
  gfx.text("hello genflust", 8, 168, 7)
end
```

Exemplos executáveis em [`examples/`](examples): `hello`, `bomberman` (jogo de referência
jogável), `tileset`, `vfx`, `plugins` e `net_duel`. Controladores reutilizáveis de gênero
em [`kits/`](kits).

## CLI em resumo

| Objetivo | Comando |
|---|---|
| Criar projeto ou arquivo | `engine new <nome> [--template platformer\|topdown\|shmup\|puzzle]`, `engine scaffold system\|entity\|controller\|scene <nome>` |
| Validar | `engine check` |
| Construir, rodar e verificar | `engine cycle [--frames N] [--expect "..."]` |
| Rodar headless / com janela | `engine run [--frames N] [--seed S] [--record]`, `engine run --window` (feature `desktop`) |
| Testar o jogo | `engine test [--expect "player.pos.x==5 @frame 10"]` |
| Ver o jogo | `engine screenshot`, `engine filmstrip --frames 0,10`, `engine ascii`, `engine state`, `engine log` |
| Diagnosticar | `engine why invisible\|not-moving\|no-message\|no-event\|no-sound\|relation <alvo>` |
| Replay e snapshots | `engine replay out/inputs.toon`, `engine snapshot save\|restore <arquivo>`, `engine rewind <frames>` |
| Contexto para agentes | `engine map`, `engine status`, `engine resume`, `engine docs <tópico>`, `engine examples [tema]`, `engine search "<intenção>"` |
| Live View e editores | `engine live [--window]`, `engine edit sprite\|vfx\|scene <nome>` (feature `editor`) |
| Servidor MCP | `engine mcp`, `engine mcp install claude-code\|cursor\|codex` |
| Empacotar e distribuir | `engine build [--target linux\|windows] [--profile dev\|release]`, `cargo xtask release --verify` |

Flags globais: `--format toon|json|text`, `--budget N`, `--full`, `--page N`,
`--since last`. A saída fica silenciosa no sucesso, a menos que um valor seja pedido.

## Arquitetura

As dependências apontam para dentro: ferramentas → capacidades → núcleo → `api` (só
contratos). O `cargo xtask arch-check` garante o grafo e os limites de arquivo no CI.

| Camada | Crates |
|---|---|
| Contratos | `api` |
| Núcleo | `events`, `core`, `ecs`, `math` |
| Capacidades | `gfx`, `input`, `assets`, `pak`, `audio`, `physics`, `juice`, `script`, `registry`, `schema`, `net` |
| Ferramentas | `cli`, `fmt-toon`, `fmt-json`, `fmt-text`, `live`, `window`, `mcp`, `editor-core`, `editor-gpui` |
| Raiz | `app` (binário: `engine`) |
| Ferramentas de dev e release | `xtask`, `contract-suite` |

Os contratos de formato, as regras de runtime e as fronteiras entre crates estão em
[docs/visao.md](docs/visao.md); cada decisão com seus trade-offs vira um ADR em
[docs/adr/](docs/adr/README.md).

### Features opcionais

O build padrão é headless. Features Cargo opcionais no `app`:

| Feature | O que habilita |
|---|---|
| `desktop` | Janela nativa (`winit` + `softbuffer`), `engine run --window` |
| `editor` | Editores GPUI e Live View interativa (`engine edit …`, `engine live --window`) |
| `net` | Netcode modular: transporte UDP, STUN/ICE/TURN, DHT assinado, snapshot v2 e auxiliares de rollback |
| `math-q32` | Backend de matemática Q32.32 opcional para experimentos de netcode |
| `luau-jit` | JIT de Luau por função, experimental (desligado por padrão; medir antes) |

## Modelo de projeto

- **Entidades** têm uma identidade (`ent`), componentes opcionais e um controlador
  opcional; o armazenamento é SoA no `ecs`, com handles geracionais.
- **Cenas** são TOML: entidades, componentes e relações são dados. IDs de runtime nunca
  vão para arquivo; cenas usam chaves locais.
- **Controladores** são módulos Luau com `load`, `update`, `on_message`, `on_event`,
  `unload`. Mensagens e eventos entram em fila e são entregues no início do próximo tick.
- **Assets** são PNG + sidecar TOML (frames, FPS, pivô, hitbox, tags, animações). Arte
  ausente vira placeholder rotulado; `engine art todo` lista o que o humano ainda precisa
  desenhar.
- **Schemas** vêm do Rust (`crates/schema`) e geram tipos Luau, docs, validação e campos
  dos editores — não existe segundo cadastro.

## Documentação

O mapa da documentação está em [docs/README.md](docs/README.md). Boas portas de entrada:

- [docs/visao.md](docs/visao.md) — especificação da engine: pilares, arquitetura, contratos de agente e roadmap.
- [AGENTS.md](AGENTS.md) — regras de engenharia (R1–R21) para humanos e agentes que contribuem com a engine.
- [docs/estado.md](docs/estado.md) — estado atual e handoff.
- [docs/release.md](docs/release.md) — matriz e checklist de release.
- [docs/versoes.md](docs/versoes.md) — plataformas suportadas, versionamento e compatibilidade.
- [CHANGELOG.md](CHANGELOG.md) — histórico de versões.
- [llms.txt](llms.txt) — contexto L0 compacto que um agente lê antes de mexer num projeto.

A documentação de engenharia é em português; este README também existe em
[inglês](README.md), e os arquivos de comunidade estão em inglês.

## Status

**v0.1.0 — pré-1.0.** As fases 1–12 estão implementadas e verificadas no `main`: loop do
núcleo e determinismo, CLI e saída estruturada, o jogo de referência Bomberman, schemas e
diagnóstico, economia de contexto e Live View, juice e áudio, editores de pixel art e
VFX, editor de cenas e MCP completo, distribuição em `.pak`, pesquisas futuras (ADRs
0009–0016) e netcode modular. O editor de cenas e a UI estão em redesenho ativo. Mudanças
de contrato antes da 1.0 sobem a minor e ficam registradas em
[docs/versoes.md](docs/versoes.md); a evidência detalhada está em
[docs/evidencias.md](docs/evidencias.md) e [docs/fase3.md](docs/fase3.md)–[docs/fase12.md](docs/fase12.md).

Plataformas suportadas: Linux x86_64 e Windows x86_64. macOS ainda não é suportado.

## Contribuindo

Issues e pull requests são bem-vindos. Leia o [CONTRIBUTING.md](CONTRIBUTING.md) antes: o
CI é o árbitro (Linux, Windows e um container Fedora precisam ficar verdes), as regras de
arquitetura estão no [AGENTS.md](AGENTS.md) e toda mudança deve vir com um teste que
falha primeiro. As expectativas de convivência estão no
[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md); vulnerabilidades devem ser relatadas em
particular, como descrito no [SECURITY.md](SECURITY.md).

## Licença

MIT — veja [LICENSE](LICENSE).
