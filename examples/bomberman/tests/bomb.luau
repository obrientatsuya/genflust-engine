--!strict
-- Cenário: bomba ocupa a célula do jogador e permanece até o timer.
function test_update(frame: number)
  if frame == 0 then
    input.queue("space", true)
  elseif frame == 1 then
    input.queue("space", false)
  end
end

function test()
  local bombs = ent.each("bomb")
  assert(#bombs == 1, "uma bomba colocada")
  local b = bombs[1]
  assert(ent.get(b, "gx") == 2 and ent.get(b, "gy") == 2, "bomba na célula do jogador")
  assert((ent.get(b, "timer") or 0) > 0, "timer determinístico pendente")
end
