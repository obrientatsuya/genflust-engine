# Arte pendente — Bomberman

Placeholders são gerados em runtime (caixa + rótulo); o jogo é jogável sem arte
final. O agente só ajusta metadados/timing, nunca desenha pixels finais (R17).

| Nome | Tamanho | Frames | Descrição |
|---|---|---|---|
| `player_idle` | 12x12 | 1 | jogador |
| `enemy_idle` | 12x12 | 1 | inimigo |
| `wall` | 14x14 | 1 | parede rígida |
| `brick` | 14x14 | 1 | bloco destrutível |
| `bomb` | 12x12 | 2 | bomba (acesa/apagada) |
| `explosion` | 14x14 | 3 | centro/braço/fim |
| `powerup` | 10x10 | 1 | bomba/alcance |
| `exit` | 14x14 | 2 | fechada/aberta |
| `speaker` | 12x12 | 1 | opcional, não usado no MVP |
