# API Genflust (gerado do schema)

scene_schema: 1 · snapshot_schema: 1

## Funções

### ent

- `ent.new` — cria entidade; ativa na barreira do próximo tick
- `ent.spawn` — cria entidade com componentes/controlador do preset
- `ent.each` — entidades ativas/pendentes da tag em ordem estável
- `ent.kill` — agenda remoção; handle fica obsoleto
- `ent.pos` — posição x,y do Transform (E012 sem ele)
- `ent.set_vel` — intenção de velocidade (exige Transform; E013)
- `ent.set_pos` — move a posição (barreira não; uso em controlador)
- `ent.get` — estado persistente escalar
- `ent.set` — grava número/texto/boolean (tabela = E020)
- `ent.props` — cópia somente-leitura das props
- `ent.has` — consulta componente: transform|sprite|velocity|collider|controller
- `ent.alive` — true enquanto o handle está ativo
- `ent.attach` — relação espacial; ciclo = E017; socket = E018
- `ent.detach` — vira raiz mantendo a posição mundial
- `ent.controller` — troca controlador em runtime (barreira)
### evt

- `evt.emit` — evento de gameplay entregue no próximo tick
### gfx

- `gfx.clear` — limpa a tela com cor 0..31
- `gfx.rect` — retângulo preenchido
- `gfx.rectb` — contorno de retângulo
- `gfx.spr` — sprite por nome; ausente = placeholder + rótulo
- `gfx.tilemap` — desenha maps/<name>.toml assado sobre o tileset
- `gfx.anim` — desenha frame da animação no tick (avaliador compartilhado)
- `gfx.text` — texto na fonte 5x7 embutida
- `gfx.cam` — desloca a câmera
### input

- `input.down` — tecla ou ação pressionada neste tick
- `input.pressed` — transição para pressionado neste tick
- `input.released` — transição para solto neste tick
- `input.axis` — -1/0/1 (ações ou teclas; opostas = 0)
- `input.queue` — enfileira transição na fronteira (testes/replay)
### juice

- `juice.shake` — tremor curto de câmera (feature juice)
- `juice.hitstop` — congela a simulação por t segundos (feature juice)
- `juice.tween` — interpola uma prop persistente no tempo
- `juice.squash` — squash visual curto da entidade
- `juice.burst` — partículas em lote (Rust, sem entidades)
- `juice.fx` — efeito nomeado: explosion|hit|dust
- `juice.trail` — rastro visual curto da entidade (feature juice)
- `juice.number` — número/texto flutuante passageiro (feature juice)
### msg

- `msg.send` — mensagem dirigida entregue no início do próximo tick
### nav

- `nav.path` — caminho de tiles entre células (A* com orçamento; E153/E173)
- `nav.path_many` — lote de caminhos: requests[{sx,sy,tx,ty}] -> lista de caminhos
### phys

- `phys.overlap` — consulta AABB pura
- `phys.sweep` — deslocamento AABB sem colidir com sólido
- `phys.raycast` — entidades sólidas atingidas em ordem de distância
- `phys.tile_solid` — tile sólido do mapa em coordenadas de pixel (opcional)
### scene

- `scene.load` — carrega scenes/<name>.toml na barreira; falha mantém atual
- `scene.set` — define estado de sessão escalar
- `scene.get` — lê estado de sessão (nil se ausente)
### snd

- `snd.play` — toca som pelo Mixer (feature audio; canal opcional)
- `snd.play_source` — toca o AudioSource da entidade (feature audio)

## Componentes

- `transform` — posição em Q16.16 (x, y) (requer: —)
  - `x`: fixed (posição x em pixels)
  - `y`: fixed (posição y em pixels)
- `sprite` — sprite nomeado; asset ausente vira placeholder (requer: transform)
  - `asset`: string (nome do sprite)
  - `flipx`: bool (espelha em x), opcional
  - `flipy`: bool (espelha em y), opcional
- `velocity` — velocidade em Q16.16 (requer: transform)
  - `vx`: fixed (velocidade x)
  - `vy`: fixed (velocidade y)
- `collider` — AABB local para física (requer: transform)
  - `w`: fixed (largura)
  - `h`: fixed (altura)
  - `solid`: bool (corpo estático), opcional
- `audio_source` — emissor de som opcional (sound/volume/channel) (requer: transform)
  - `sound`: string (nome do som/asset)
  - `volume`: float (volume 0..1), opcional
  - `channel`: string (canal sfx|music|voice), opcional
- `controller` — controlador único por entidade (requer: —)
  - `module`: string (controllers/<module>.luau)
  - `events`: table (eventos assinados), opcional
- `props` — estado persistente escalar do controlador (requer: —)
  - `map`: table (chave → escalar)
