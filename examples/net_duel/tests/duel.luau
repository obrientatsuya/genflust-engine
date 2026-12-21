--!strict
-- Cenário de fumaça: input do jogador 0 move e pontua via controlador.
function test_update(frame: number)
  if frame == 0 then
    input.queue("right", true)
  elseif frame == 4 then
    input.queue("space", true)
  elseif frame == 6 then
    input.queue("space", false)
    input.queue("right", false)
  end
end

function test()
  local p0 = ent.each("duelist")[1]
  assert(p0, "p0 existe")
  local x = ent.pos(p0)
  assert(x and x > 40, "moveu para a direita")
  assert((ent.get(p0, "score") or 0) >= 1, "pontuou com fire")
end
