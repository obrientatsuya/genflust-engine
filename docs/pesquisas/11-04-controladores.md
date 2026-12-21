# ENG-11-04 — Múltiplos controladores independentes (pesquisa)

**Escopo:** future; núcleo continua com 1 controlador por entidade no v1.
**Decisão (ADR 0012):** manter controlador único composto internamente; não
introduzir múltiplos controladores agora.
**Evidências:** `crates/app/tests/phase11_controllers.rs`; auditoria de
`crates/{core,ecs,script,editor-core,schema}` e `kits/gameplay`.

## S01 — Cenário e custo da solução simples

`kits/gameplay` oferece quatro controladores separados em `controllers/*.luau`
(`camera` 29 linhas, `dialog` 31, `equipment` 33, `inventory` 26; 119 linhas no
total), cada um para um papel de entidade. Uma entidade que precise de dois
papéis independentes (ex.: `equipment` + `dialog`, ou `inventory` + um
controlador de reação do projeto) não pode declarar dois módulos: o schema de
cena tem `controller: Option<SceneController>` único. A solução simples atual é
um **controlador composto**: um módulo com funções internas chamadas em ordem
explícita. O protótipo `composed_single_controller_handles_same_two_behavior_case`
mostra que isso resolve o cenário sem mudança de núcleo (ordem explícita
`inventory -> equip`, estado escalar, zero API nova). O custo de suportar N
controladores tocaria 32 arquivos que mencionam controller em `core`, `ecs`,
`script`, `editor-core` e `schema` (schema de cena, `World`/snapshot, instâncias
e entrega, inspetor de cena, tipos/L0), além de migração de autorização.

## S02 — Modelo de conflitos, ordem e fases (protótipo)

Regras verificáveis no protótipo `MultiWorld` (test-only):
- cada controlador tem `name` único, `phase ∈ {Input, Update, Late}`, `priority:i32`
  e lista declarada de propriedades compartilhadas que escreve;
- ordem estável: `(phase, priority, name)` — empate nunca depende de última
  escrita nem de ordem de inserção;
- **ownership de escrita:** duas declarações para a mesma propriedade
  compartilhada = erro `E300` antes de qualquer load (não "último vence");
  escrever sem declarar = `E301`; leituras são livres;
- estados privados por controlador são namespaced e não conflitam;
- **mensagens entre controladores:** `send_message(from, to, name, payload)`
  apenas enfileira (`pending`, limite 64 = `E304`; remetente desconhecido/nome
  vazio = `E305`; entrega nunca síncrona/recursiva); no início do tick seguinte
  as mensagens são entregues em ordem FIFO de emissão, com log
  `deliver:from->to:name` e efeito no estado do destinatário; destino removido
  antes da entrega gera diagnóstico `E312` (nunca descartado em silêncio); o
  snapshot inclui a fila pendente.
Testes: ordem determinística com 4 controladores; conflito rejeitado antes do
load; escrita não autorizada diagnosticada com controlador e chave; mensagens
bidirecionais ordenadas, não reentrantes, fila cheia `E304`, remetente/nome
inválidos `E305`, destino removido `E312` e retomada determinística por
snapshot.

## S03 — Lifecycle, snapshot, reload e migração (protótipo)

Protótipo testa:
- load na ordem determinística; unload em ordem reversa, continuando após falha
  de um unload (`E302` diagnosticado) e removendo estado/recursos;
- snapshot restaura specs, estados por controlador, propriedades compartilhadas
  e log de execução; continuar após restore é determinístico;
- reload com schemas compatíveis preserva estado; mudança de phase/priority/
  writes exige reinício explícito da cena (`E303`);
- projeto existente (`[entities.controller]`) permanece compatível se a opção
  futura for aditiva (`[[entities.controllers]]` opcional), sem remover o campo
  único.

## Decisão

Manter um controlador por entidade no v1; composição interna é suficiente para
os kits e o jogo de referência. Qualquer proposta futura só avança com cenário
real que não possa ser composto internamente, regras acima (fases/prioridade/
ownership explícitos, sem last-writer) e suíte de lifecycle/snapshot/migração
aprovada; sem task de implementação no v1.
