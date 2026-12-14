--!strict
-- Cenário: coletável altera estado persistente por mensagem dirigida.
local spawned = false

function test_update(frame: number)
  if frame == 0 and not spawned then
    spawned = true
    local player = ent.each("player")[1]
    local x, y = ent.pos(player)
    local e = ent.spawn("powerup", x, y)
    ent.set(e, "gx", ent.get(player, "gx"))
    ent.set(e, "gy", ent.get(player, "gy"))
    ent.set(e, "kind", 1)
  end
end

function test()
  local player = ent.each("player")[1]
  assert(ent.get(player, "range") == 3, "power-up de alcance coletado")
  assert(#ent.each("powerup") == 0, "coletável removido sem órfão")
end
