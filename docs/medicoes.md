# Medições (fase 1)

Registro de medições manuais com máquina, build, seed e amostragem declarados
(ENGINE_VISION2 §3.6; R19: medir antes de otimizar). Números de máquina local
não são baseline de CI.

## Check inicial (#86)

- **Data:** 2026-12-12.
- **Máquina:** AMD Ryzen 5 5600GT, Windows 11 Pro 10.0.26200.
- **Build:** release (`lto = "fat"`, `codegen-units = 1`, `panic = "abort"`,
  `strip = true`), rustc 1.99.1; comparação com debug.
- **Fixture:** `examples/hello` (seed padrão 42; `check` não aceita `--seed`).
- **Método:** relógio de parede de `engine check` a partir da pasta do
  projeto, incluindo startup do processo. 30 amostras no release e 15 no
  debug; mediana, média, mínimo e máximo.

| Build | n | mediana | média | mínimo | máximo |
|---|---:|---:|---:|---:|---:|
| release | 30 | 8,60 ms | 10,04 ms | 8,10 ms | 49,36 ms |
| debug | 15 | 9,61 ms | 10,18 ms | 8,84 ms | 15,91 ms |

O máximo do release é um outlier de agendamento do SO; a mediana é a leitura
útil. O custo é dominado pelo startup do processo nesta fixture pequena.

**Reproduzir (PowerShell):**

```powershell
cargo build -p app --release
cd examples/hello
1..30 | ForEach-Object {
  $sw = [Diagnostics.Stopwatch]::StartNew()
  ../../target/release/engine.exe check
  $sw.Stop()
  $sw.Elapsed.TotalMilliseconds
}
```

**Limites:** meta de boot <100 ms atendida com folga; sem baseline
automático de `check` até `engine bench`/`profile` (fase 2). Medir também em
hardware fraco antes de congelar orçamento.

## Check com typecheck (#83)

- **Data/máquina/build:** a mesma da medição acima.
- **Método:** 30 amostras de `engine check` em `examples/hello` com o
  `luau-analyze` 0.750 vendorizado (processo separado, incluindo startup).
- **Resultado:** mediana **24,47 ms**, média 25,97 ms, mínimo 22,83 ms, máximo
  73,48 ms (outlier de agendamento).
- **Delta:** ~16 ms sobre o check sem typecheck (8,60 ms), dominado pelo
  startup do analisador. Ainda muito abaixo dos 100 ms de boot.
- **Reproduzir:** o mesmo laço acima com `target/release/engine.exe check`.


## Fixed Q16.16 (#50)

- **Data/máquina/build:** a mesma da medição acima.
- **Método:** `core/tests/fixed.rs::bench_fixed_ops`, 1.000.000 de operações por
  caso, `black_box`, release e debug.
- **Reproduzir:** `cargo test -p core --test fixed --release -- --ignored --nocapture`.

| Build | mul | sqrt | sin |
|---|---:|---:|---:|
| release | 2,59 ns/op | 28,50 ns/op | 26,61 ns/op |
| debug | 45,88 ns/op | 65,98 ns/op | 286,26 ns/op |

**Contexto:** a decisão Q16.16 (16 inteiros + 16 fracionários) cobre um mapa de
MOBA (~15 mil unidades) com folga em ±32768 e mantém `Transform` em 8 bytes.
A migração de `Transform`/`Velocity`/cena e o `atan2` ficam para a física
(fase 3); o número acima mede o núcleo matemático, não o custo no jogo.

## Janela (#108)

- **Data/máquina/build:** 2026-12-13; AMD Ryzen 5 5600GT, Windows 11;
  release com `--features desktop` e depois debug.
- **Método:** `engine run --window --frames N --stats` em `examples/hello`
  (janela 640×360, vsync on = limite de frame; `Instant` em volta de
  tick/present).
- **Reproduzir:**

```bash
cargo build -p app --features desktop --release
cd examples/hello
../../target/release/engine.exe run --window --frames 180 --stats
```

| Build | frames | ticks | dropped | tick_avg | present_avg | fps |
|---|---:|---:|---:|---:|---:|---:|
| release | 181 | 180 | 0 | 0,10 ms | 0,89 ms | 60,1 |
| debug | 121 | 120 | 0 | 0,37 ms | 6,49 ms | 60,3 |

`--stats` imprime ao fechar:

```text
window: frames=N ticks=N dropped=N tick_avg=Xms present_avg=Yms fps=Z
```

**Limite:** `softbuffer` não controla vsync de hardware; `--vsync on` limita o
loop ao próximo tick e `off` remove a espera. A medição acima é Windows; Linux
só tem o build/teste da feature no CI (headless).

## Profile/bench headless (fase 2, #144)

- **Data/maquina/build:** 2026-12-14; AMD Ryzen 5 5600GT, Windows 11;
  release (`lto="fat"`, `codegen-units=1`), seed 42.
- **Fixture:** `examples/hello`, 300 frames headless.
- **Reproduzir:**

```bash
cargo build -p app --release
cd examples/hello
../../target/release/engine.exe profile --frames 300
../../target/release/engine.exe bench --frames 300
```

| Comando | frames | frame_ms | fps | hash |
|---|---:|---:|---:|---|
| profile | 300 | 0,054 | - | e18cc9764c1547b1 |
| bench #1 | 300 | 0,054 | 18587,5 | e18cc9764c1547b1 |
| bench #2 | 300 | 0,054 | 18535,6 | e18cc9764c1547b1 |

No profile, `barrier=0,000 ms`, `tick=0,002 ms`, `raster=0,002 ms`,
`hash=0,050 ms`. O hash FNV do framebuffer domina nesta fixture; o tempo
varia entre execucoes, o hash nao. Numeros locais nao sao baseline de CI
(o `perf-budget` self-hosted entra na fase 6).

## Ponte Rust-Luau (#11)

- **Data/maquina/build:** 2026-12-14; AMD Ryzen 5 5600GT, Windows 11; release
  (rustc 1.99.1, mlua 0.11/Luau).
- **Metodo:** `crates/script/tests/bridge.rs`; 100.000 leituras, 5 amostras
  (mediana); copia de 64 KiB por 200 iteracoes.
- **Reproduzir:**

```bash
cargo test -p script --test bridge --release -- --ignored --nocapture
```

| Variante | ns/op |
|---|---:|
| FFI minima por chamada | 63,0 |
| `buffer.readf32` no Luau | 71,1 |
| tabela Luau pre-preenchida | 34,5 |

| Copia 64 KiB | ms/op | MiB/s |
|---|---:|---:|
| `create_buffer` (aloca + copia) | 0,024 | 2597 |
| `write_bytes` no buffer existente | 0,001 | 61155 |
| `to_vec` (buffer -> Rust) | 0,001 | 49643 |

O FFI minimo e um piso: `ent.pos` real adiciona lock/validacao. Mesmo assim,
buffer nao ganhou por acesso isolado. Decisao no ADR 0006: manter FFI por
chamada na fase 1/2 e revisitar buffers na fase 6 com o jogo de referencia.

**Ownership:** o buffer pertence a VM Luau; `create_buffer`/ `write_bytes`/
`to_vec` copiam, nenhum ponteiro Rust e retido entre chamadas e GC/recriacao
invalida visoes antigas. O estado das entidades continua em Rust/SoA; comandos
voltam por buffer separado com versao/epoch.


## Fase 6: juice/áudio, buffer e perf-budget

- **Data/máquina/build:** 2026-12-14; Windows 11; debug (`target/debug/engine.exe`).
- **Método:** `cargo xtask perf-budget --machine dev-windows` roda `engine bench --frames 300` em `examples/hello` e compara com `perf/baselines.toml`.
- **Resultado local:** ≈4050 fps; baseline declarado 1000; piso de 95% (950) atendido. Números locais não são baseline de CI; o workflow continua manual/self-hosted.
- **GC:** `ScriptHost::gc_step` faz passo incremental de 4 KiB por frame; a meta de pausa p99 do Luau não foi medida nesta rodada.
- **Buffer:** `ecs::PositionBuffer` é reutilizado entre frames (teste `bridge::tests::buffer_reuses_capacity_and_mirrors_world`); `ent.pos` continua por chamada até o perfil do jogo justificar o buffer no hot path (ADR 0006/R19).
- **Juice/áudio:** determinismo verificado por hash de 3 frames e `played_sounds`; o backend de áudio de dispositivo segue opcional.
## Fase 6 — raster, partículas e Luau nativo (2026-12-19)

- **Máquina/build:** AMD Ryzen 5 5600GT, Windows 11; `cargo test` debug.
- **Raster/paleta (`crates/gfx/tests/raster_opt.rs --ignored --nocapture`):**
  20.000 lotes de 2 sprites 16×16 (um opaco, um com transparência) em 320×180:
  `Raster` otimizado **16,34 ms** vs referência ingênua **36,83 ms** (~2,25×),
  pixels idênticos no teste de equivalência; conversão de paleta em 200×
  320×180 pixels: LUT **47,79 ms** vs chamada direta a `Palette::rgba`
  **58,77 ms** (~1,23×). Decisão: manter clipping prévio + fast path opaco +
  LUT; sem atlas neste estágio (sprites indexados já são locais à cache e o
  formato fonte é PNG+TOML; atlas fica para o `.pak` da fase 10).
- **Partículas (`crates/juice/tests/alloc_budget.rs`):** allocator contador
  em teste isolado; 120 ticks estáveis com 64 partículas = **0 alocações de
  heap**; pool limitado a 512 e capacidade reutilizada.
- **Luau nativo (`crates/script/tests/luau_jit.rs --ignored --nocapture`):**
  loop de 200k iterações ×5: interpretador **19,40 ms**, `--features luau-jit`
  **15,39 ms** (~1,26×). Abaixo do critério 1,5× do ADR 0004 H3; feature
  opt-in permanece desligada por padrão e o fallback interpretado é o testado
  no CI.
- **Física (`crates/physics/src/physics_tests.rs::bench_broadphase_many_entities`):**
  100 corpos móveis + 400 sólidos em grade, 60 ticks (debug): spatial hash
  incremental **98,48 ms** vs varredura bruta **184,64 ms** (~1,87×);
  `Physics::set_broadphase(false)` permanece para medir/desligar e projetos
  sem colisores/velocity pulam o system (`cargo test -p physics`).
- **Agente (`cargo xtask agent-bench --out docs/agent-bench.md`):** 3 tarefas
  reais, 4 attempts, 8 chamadas em ambos os formatos; TOON **462 tokens** vs
  JSON **724 tokens** (razão 0,64), `docs/agent-bench.md` publicado.
## Fase 6 — perf-budget/report (2026-12-19)

- **Máquina:** AMD Ryzen 5 5600GT, Windows 11; build release com
  `lto="fat"`, `strip=true`.
- **Comandos:** `cargo xtask perf-budget --machine dev-windows`,
  `--machine release-windows`, `--machine low-end` e
  `--machine release-windows --report --out docs/perf-report.md`.
- **Resultados (amostras locais):**
  - `dev-windows` (debug, warmup 60 + 300×2): **17.175 fps** (runs
    17.252/17.175, spread 77; baseline 1000, piso 950);
  - `release-windows` (release, warmup 60 + 300×2): **17.753 fps**
    (runs 17.753/17.760, spread 7; baseline 12000, piso 11400);
  - `low-end` (perfil declarado conservador, warmup 30 + 180×2):
    **16.999 fps** contra baseline 250 (piso 237,5) — identifica o perfil
    sem rebaixar metas silenciosamente.
  - `docs/perf-report.md` (perfil release): binário release **4,81 MB**
    (<=5 MB), boot `engine check` mediana **25,10 ms** (<=100 ms) e RSS
    idle **6,07 MB** (<=30 MB) — valores gerados pelo comando acima.
- **Decisão:** `perf/baselines.toml` declara `warmup_frames`,
  `sample_frames`, `profile`, `hardware` e `tier`; `perf-budget` usa o
  binário do perfil (`release` exige `target/release/engine`) e roda duas
  amostras para reportar spread. O perfil `low-end` fica registrado como
  baseline declarada para máquinas menores; CI compartilhado não roda
  `perf-budget`.
## Fase 10 ? distribuicao, SIMD e qualidade de release (2026-12-19)

- **Maquina/build:** AMD Ryzen 5 5600GT, Windows 11; `cargo build -p app --release --locked` (LTO fat, codegen-units 1, panic abort, strip).
- **SIMD LUT de paleta:** `cargo test -p gfx --test simd_dispatch --release -- --ignored --nocapture` ? variante `avx2`, 400 frames 320x180: escalar 10,37 ms vs dispatch 7,89 ms (**1,31x**), `hash_equal=true`, checksum igual (fallback baseline permanece testado).
- **Pacote/release:** `cargo xtask release --no-build --verify --out out/release` gerou `genflust-0.1.0-windows` com `engine.exe` 5.242.880 bytes (5,00 MiB), `llms.txt`, `tools/luau-analyze.exe` + licenca, `provenance.toon`/checksums SHA-256; verificacao limpa `build -> clean run/test/record/replay` ok.
- **Perf release:** `cargo xtask perf-budget --machine release-windows` **17.491,0 fps** (runs 17.739,3/17.491,0, spread 248,3; baseline 12.000, piso 11.400); `docs/perf-report.md`: binario 5,00 MiB, boot 21,83 ms, RSS idle 6,05 MB; `examples/hello bench --frames 300` 17.715,4 fps / 0,056 ms hash `e18cc9764c1547b1`; `bomberman bench --frames 300` 5.279,1 fps / 0,189 ms.
- **Metas de entidades (release):** cena 1000 entidades (transform+sprite) `bench --frames 120` 0,067 ms/frame (tick 0,008 ms); cena 10k entidades com velocity `bench --frames 120` 0,260 ms/frame com system tick 0,182 ms ? ambas <2 ms.
- **Pacote empacotado:** `phase10_package` 3/3 (hash fonte=pacote em hello/bomberman/tileset/template/VFX; atlas carregado so no primeiro sprite; mmap; E176/E025/E177; plugin opcional fora do pak quando desabilitado e carregando quando habilitado; instalacao limpa run/test/cycle/replay).

## Fase 11 ? pesquisas futuras (2026-12-19)

- **Maquina/build:** AMD Ryzen 5 5600GT / Windows 11; rustc 1.99.1; release para benchmarks ignorados.
- **Software limit:** 2000x2000 (4M px) com 1000 sprites 160x160 = **17,41 ms/frame** (>16,6 ms); 320x180 = 0,20 ms; 1920x1080 = 15,40 ms (160x160) / 10,90 ms (128x128).
- **Raster paralelo:** 1920x1080 faixas disjuntas hashes identicos; 1 thread 2,100 ms vs 2/4/8 threads 2,258/2,244/2,299 ms (0,91-0,94x). Pipeline 320x180 0,0553 -> 0,0547 ms (1,01x), hashes iguais, **latencia +1 frame**.
- **Rede/rollback (Bomberman seed 42):** snapshot 22.853 bytes (~1.339 KiB/s a 60 Hz); restore+4 ticks 3,886 ms vs tick 0,176 ms; janela 8 frames ~183 KB; rollback diverge com estado mutavel de controlador/VM (`rollback_hash_equal=false`), enquanto projeto com estado escalar via `ent.get/set` restaura deterministico.
- **Cenas:** montar cena de 1000 entidades = 0,510 ms; snapshot 105.522 bytes; transicao com Registry real compartilhado (asset shared.png 4096 px, mesmo Arc/storage, sem recarga/dup) = 6,215 ms, snapshot 129.860 bytes, deterministico=true.
- **WASM real (studies/wasm-host, wasmi 2.0.6, crate dev-only):** Windows x86_64, 5 execucoes release: host_binary_bytes=1.519.104 (1,45 MiB), valid_wasm_bytes=126, compile 6,98-7,44 us, instantiate 32,15-33,66 us, run_call 110,5-111,3 ns (com memoria + import env.log, fuel 12/chamada); 3/3 testes de sandbox; grafo normal 8 crates; engine+host 6,76 MB > teto 5 MB; Linux apenas compile-check/CI (sem execucao local).

## Fase 12 ? netcode modular, snapshot completo e math Q32 (2026-12-20)
- **Maquina/build:** AMD Ryzen 5 5600GT / Windows 11; rustc 1.99.1; testes debug e benchmark release offline.
- **Rollback Bomberman (release, seed 42):** snapshot 23.128 bytes (~1.355,2 KiB/s a 60 Hz se replicado inteiro), rollback 4 ticks 2,304 ms vs tick 0,1921 ms, janela 8 frames ~185 KB, `rollback_hash_equal=true` (antes divergia por estado self de controlador).
- **Testes:** `net` 3 unit + 8 integracao (perda/dup/reordenacao/retry/wrap, rollback/predicao, STUN/hole-punch/relay, DHT announce/resolve/revoke, sessao sync/resync/failover/snapshot corrompido); `phase12_state` 4/4; `phase12_net` com feature net 3/3 (2 processos UDP + CLI); `phase12_math` Q16 1/1 e Q32 2/2; math q32 1/1; `arch-check` 402 arquivos/15 traits/50 API/0 gerados.
- **CLI manual:** 2 processos `engine net` 8 frames (Windows): ambos `frame_hash=e64d5c93f6cd3725`, `state_hash=b2f9a80f29d5f757`, `rollbacks=0`.
- **Orcamento:** feature opcional `net`/`math-q32` fora do binario default; sem teto rigido de 5 MB para builds com plugins/v1.1+; default segue minimo e medido pelo `perf-budget`.
- **Limites:** DHT/NAT/relay testados em loopback/local (STUN fake/bootstrap local); sem smoke WAN real, sem anticheat, CLI headless sem teclado/janela.
- **Complemento P12-08/09/11/13:** DHT Ed25519 (rejeita registro/relay adulterado); host nativo com hooks/ciclo/L0 e active_native_l0; runtime/CLI DHT descoberta.
- **Complemento ICE full/mesh + TURN (P12-09):** ICE com pap?is/credenciais ufrag+pwd/MESSAGE-INTEGRITY HMAC-SHA1/checklist timers+retries/peer-reflexive/USE-CANDIDATE/nomina??o e mesh multi-peer; NAT restrito simulado via proxy sockets; TURN UDP subset com long-term auth (401+REALM/NONCE+MD5+MI), Allocate/Refresh/CreatePermission/ChannelBind/ChannelData/Send+Data Indication e transporte UdpTransport sobre ChannelData; runtime/CLI fallback TURN e mesh 3 peers. Testes: `net` 8 unit + 14 `phase12_net` + 4 `phase12_turn` + 1 `phase12_rtcp`; `app --features net --test phase12_net` 10/10; `arch-check` 427 arquivos/16 traits/50 API.
- **Complemento RTP/RTCP subset (P12-09):** codec RTP V=2 (marker/PT/seq/timestamp/SSRC/CSRC/padding, sem extens?es) + RTCP SR/RR/BYE/APP compound com padding e report blocks, mux RFC 5761 (`is_rtcp`/`demux`, PT RTP 64..95 rejeitado); roundtrip RTP+RTCP sobre ChannelData TURN; testes unit?rios RTCP/RTP e `phase12_rtcp`.
