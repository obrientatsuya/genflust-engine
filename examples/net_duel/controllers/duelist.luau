--!strict
-- Controlador determinístico e snapshot-safe (self só com dados escalares).
local Duelist = {}

function Duelist.new(e: number)
  return { score = 0, cooldown = 0 }
end

function Duelist.update(self: any, e: number, dt: number)
  local player = ent.get(e, "player") or 0
  local x, y = ent.pos(e)
  local dir = if player == 0 then "right" else "left"
  if input.down(dir, player) then
    local dx = if player == 0 then 1 else -1
    local nx = math.max(4, math.min(308, x + dx))
    ent.set_pos(e, nx, y)
  end
  if self.cooldown > 0 then
    self.cooldown -= 1
  end
  if input.pressed("fire", player) and self.cooldown <= 0 then
    self.cooldown = 6
    self.score += 1
    ent.set(e, "score", self.score)
  end
end

return Duelist
