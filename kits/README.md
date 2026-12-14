# Kits de gênero

Kits são plugins Luau oficiais (presets, controladores, cenas e cenários), fora
do núcleo. O runtime mínimo não os carrega: um projeto só paga o custo quando
declara o plugin em `[plugins] enabled` ou quando escolhe um template.

- `engine new <nome> --template platformer|topdown|shmup|puzzle` gera um kit
  executável diretamente no projeto (fonte em `crates/app/src/templates.rs`).
- `kits/topdown/` é a forma de plugin para reutilização via
  `plugins/<nome>/plugin.toml`; copie para o projeto e habilite com
  `engine plugin add topdown`.

Regra: kit melhora o jogo de referência sem obrigar outros projetos a carregar
suas capacidades (§9 fase 6).
