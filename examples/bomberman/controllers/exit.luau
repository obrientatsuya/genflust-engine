--!strict
-- Saída: abre após os inimigos e publica `win` quando o jogador entra.
local Exit = {}

function Exit.update(self: any, e: number, dt: number)
  if ent.get(e, "open") ~= 1 then
    return
  end
  local player = ent.each("player")[1]
  if not player or ent.get(player, "alive") == 0 then
    return
  end
  if ent.get(player, "gx") == ent.get(e, "gx") and ent.get(player, "gy") == ent.get(e, "gy") then
    evt.emit("win", {})
  end
end

return Exit
