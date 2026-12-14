--!strict
-- Bomba: timer determinístico, detona uma vez e some.
local Bomb = {}

function Bomb.load(self: any, e: number)
  self.done = false
end

function Bomb.update(self: any, e: number, dt: number)
  if self.done then
    return
  end
  local timer = (ent.get(e, "timer") or 90) - 1
  ent.set(e, "timer", timer)
  if timer > 0 then
    return
  end
  self.done = true
  local x = ent.get(e, "gx") or 1
  local y = ent.get(e, "gy") or 1
  evt.emit("explosion", { x = x, y = y, range = ent.get(e, "range") or 2 })
  ent.kill(e)
end

function Bomb.unload(self: any, e: number)
  scene.set("last_bomb", e)
end

return Bomb
