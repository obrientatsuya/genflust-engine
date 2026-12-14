--!strict
-- Power-up: coleta por proximidade, mensagem dirigida e remoção no mesmo tick.
local Powerup = {}

function Powerup.update(self: any, e: number, dt: number)
  local player = ent.each("player")[1]
  if not player or ent.get(player, "alive") == 0 then
    return
  end
  local px = ent.get(player, "gx")
  local py = ent.get(player, "gy")
  if px == ent.get(e, "gx") and py == ent.get(e, "gy") then
    msg.send(player, "collect", { kind = ent.get(e, "kind") or 0 })
    ent.kill(e)
  end
end

return Powerup
