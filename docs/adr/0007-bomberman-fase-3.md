# ADR 0007 — Jogo de referência da fase 3: Bomberman

**Status:** aceito em 2026-12-14 (decisão do dono). Substitui o ADR 0003 como
escopo do primeiro jogo.

## Contexto

O ADR 0003 definia um jogo de referência com Player/NPC, espada, porta e troca
de cena. O dono decidiu usar **Bomberman** como jogo de referência da fase 3,
porque ele exercita grid, bombas, explosões em cadeia, inimigos, power-ups,
morte/reinício e níveis — com escopo visual simples e determinístico.

A engine continua a mesma: entidades, controladores, mensagens/eventos,
colisão, cenas e presets serão validados pelo jogo, não substituídos por ele.

## Decisão

1. **Jogo:** Bomberman 2D em grid, 320x180, placeholders até arte humana.
2. **Mecânicas mínimas:**
   - jogador move tile a tile e coloca bombas;
   - bomba detona por timer determinístico, propaga em cruz e para em parede
     rígida;
   - blocos destrutíveis somem e podem liberar power-ups de capacidade/alcance;
   - inimigos simples matam por contato e podem ser mortos pela explosão;
   - saída abre quando os inimigos morrem; entrar nela vence o nível;
   - morte/reinício ou avanço de nível sem vazar entidades/ouvintes/filas.
3. **Meios obrigatórios:** `cycle`, `test --expect`, `llms.txt`/AGENTS mínimos,
   controlador único por entidade, mensagens/eventos ordenados, attach/detach
   onde houver associação, presets e troca de cena.
4. **Presets adaptados:** `player`, `enemy`, `wall`, `brick`, `bomb`,
   `explosion`, `powerup`, `exit`, `empty`, `relay`.
5. **Arte:** placeholders (caixa + rótulo) e `ART_TODO.md`; o agente ajusta
   metadados/timing, não pixels finais.
6. **Aceite:** agente cria e corrige o Bomberman pelo CLI, com check, run,
   screenshot, replay e testes de comportamento/ciclo de vida.

## Mapeamento no backlog da fase 3

- `ENG-03-01` controlador único → jogador/inimigos.
- `ENG-03-02` mensagens → bomba/explosão/dano.
- `ENG-03-03` eventos → coleta, explosão, morte, vitória.
- `ENG-03-04` attach/detach → associação lógica de bomba/power-up quando houver.
- `ENG-03-05` troca de cena → próximo nível/reinício.
- `ENG-03-06` movimento/colisão → grid, paredes, blocos e explosão.
- `ENG-03-07` presets → player/enemy/wall/brick/bomb/powerup/exit.
- `ENG-03-08` bombas/explosões/power-ups (substitui espada/porta).
- `ENG-03-09` testes Luau/expectativas.
- `ENG-03-10` cycle.
- `ENG-03-11` `engine new`/docs.
- `ENG-03-12` validação do Bomberman.

## Exclusões do MVP

- Multijogador/networking, sprites finais, editor de níveis, áudio obrigatório.
- Múltiplos controladores por entidade, ossos, plugins nativos dinâmicos.
- Backend GPU de raster; a apresentação continua na CPU.

## Consequências

- O ADR 0003 fica como histórico; issues da fase 3 usam nomes de Bomberman.
- O jogo pode começar como exemplo Luau sobre a API atual e migrar para os
  controladores/eventos conforme as tasks da fase 3 fecharem.
- Placeholders são primeira classe; a ausência de arte não bloqueia o aceite.
