# Correcao: familia da fonte de icones (RPG Awesome) nao resolvia no GPUI (2026-12-29)

## Sintoma

Dono abriu as janelas e nao viu os icones (achou que nao estava funcionando).

## Causa raiz

`ICON_FONT_FAMILY` era `"RPGAwesome"` (o alias do `@font-face` no CSS do pack), mas o name table do
`rpgawesome-webfont.ttf` registra a familia como **`rpg-awesome`** (nameID 1, plataformas 1 e 3; nameID 4
tambem `rpg-awesome`). O GPUI resolve `font_family(...)` pelo nome interno do TTF: pedir `RPGAwesome` nao
encontra a familia e cai no fallback; os codepoints sao PUA (U+E900..U+EAEE), entao os glifos nao aparecem.

O teste `ui_icons` so conferia a constante contra o proprio contrato (que copiou o alias do CSS), nunca
contra o TTF. O Reviewer checou que os codepoints estavam no `cmap`, mas nao o nome da familia.

## RED (antes do fix)

```
cargo test -p editor-gpui --test ui_icons
test font_family_and_sha_are_the_contract_values ... FAILED
test font_family_matches_the_family_registered_in_the_ttf_name_table ... FAILED
  left: "RPGAwesome"
 right: "rpg-awesome"
test result: FAILED. 6 passed; 2 failed
```

Novo teste `font_family_matches_the_family_registered_in_the_ttf_name_table` le a tabela `name` do TTF
embutido (nameID 1, prefere plataforma 3/Windows) e exige `ICON_FONT_FAMILY == familia real do arquivo`.
Commit RED `313ee26`.

## GREEN

- `crates/editor-gpui/src/design_icons.rs`: `ICON_FONT_FAMILY = "rpg-awesome"` (doc explica o alias do CSS).
- `contracts/ui-contracts.md` secao 4, `ACCEPTANCE_CRITERIA.md` AC-4 e `DESIGN.md`: familia `rpg-awesome`
  (nameID 1 do TTF), com a nota do alias `RPGAwesome` do CSS.
- Commit GREEN `5b909ac`.

## Verificacao

```
cargo test -p editor-gpui                       -> 42 passed, 0 failed
cargo test -p editor-gpui --features gpui       -> 7 suites ok, 0 failed
cargo fmt --check && cargo clippy --all-targets -- -D warnings  -> ok
cargo xtask arch-check                          -> ok (435 arquivos)
cargo build -p app --features editor            -> ok; engine.exe 22:02
```

Verificacao visual local (screenshots em `C:/Users/Administrator/Temp/`: `scriptorium-live.png`,
`scriptorium-sprite.png`, `scriptorium-scene.png`):

- Live View (`examples/bomberman`): icone rune-stone no cartouche `+--[ GENFLUST ]--+`, sword na trilha
  `LIVE / bomberman`, torch no carimbo `[>] LIVE`, tower em `SCENE`, shield/gem em `COMPONENTS`,
  hourglass em `TIMELINE`, `LockedFortress` no estado travado; jogo segue colorido.
- Sprite editor (`examples/tileset`): quill-ink em `SPRITES`, `save` em New/Import, compass em Guide,
  cog em Commands, icones por ferramenta (quill-ink Pencil, scroll Eraser, key Eyedropper, sword Line,
  shield Rectangle/Rect fill, gem Ellipse/Ellipse fill, anvil Bucket, compass Select, metal-gate Move),
  gem em ASSETS, hourglass em LAYERS, book em FILES.
- Scene editor (`examples/bomberman`): mesmos cartouche/icones de rail e acoes.
- VFX editor (`scriptorium-vfx-demo`): mesma familia registrada (window.rs/live_open.rs usam o mesmo const).

## Licao

Contrato copiado do CSS nao e prova: constante de fonte tem que ser confrontada com o proprio arquivo
(name table do TTF), assim como os glifos ja eram confrontados com o cmap.
