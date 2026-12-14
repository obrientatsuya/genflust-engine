--!strict
-- Cenário: input do jogador move uma célula no grid e a posição acompanha.
function test_update(frame: number)
  if frame == 0 then
    input.queue("right", true)
  elseif frame == 6 then
    input.queue("right", false)
  end
end

function test()
  local player = ent.each("player")[1]
  assert(player, "player existe")
  local gx = ent.get(player, "gx")
  assert(gx and gx > 2, "jogador saiu da célula inicial")
  local x = ent.pos(player)
  assert(x == 69 + (gx - 1) * 14, "posição acompanha o grid")
end
