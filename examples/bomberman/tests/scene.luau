--!strict
-- Cenário: troca de cena prepara um mundo novo sem handles antigos.
local old_player = 0

function test_update(frame: number)
  if frame == 0 then
    old_player = ent.each("player")[1]
    scene.load("level1")
  end
end

function test()
  local player = ent.each("player")[1]
  assert(player, "player da cena nova")
  assert(player ~= old_player, "handle da cena anterior não é reutilizado")
  assert(#ent.each("wall") > 0, "grid remontado")
  assert(#ent.each("game") == 1, "um coordenador por cena")
  assert(scene.get("last_player") ~= nil, "unload da cena anterior executou")
  assert(scene.get("last_player") ~= player, "unload recebeu o handle antigo")
end
