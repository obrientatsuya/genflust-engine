--!strict
-- Cenário: bomba ocupa a célula, detona e executa unload ao ser removida.
local placed = false

function test_update(frame: number)
  if frame == 0 then
    input.queue("space", true)
  elseif frame == 1 then
    input.queue("space", false)
    placed = #ent.each("bomb") == 1
  elseif frame == 2 then
    local bomb = ent.each("bomb")[1]
    if bomb then
      ent.set(bomb, "timer", 1)
    end
  end
end

function test()
  assert(placed, "uma bomba colocada na célula do jogador")
  assert(#ent.each("bomb") == 0, "bomba removida após detonar")
  assert(scene.get("last_bomb") ~= nil, "unload executado na remoção")
end
