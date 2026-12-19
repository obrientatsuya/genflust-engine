--!strict
-- Camera kit (ENG-06-14): a camera entity follows a target via message; identity/scale stable.
local Camera = {}

function Camera.load(self: any, e: number)
  if ent.get(e, "follow") == nil then ent.set(e, "follow", 0.15) end
end

function Camera.on_message(self: any, e: number, name: string, payload: any)
  if name == "follow" and type(payload) == "table" and type(payload.target) == "number" then
    ent.set(e, "target", payload.target)
  elseif name == "follow_speed" and type(payload) == "table" and type(payload.value) == "number" then
    local v = payload.value
    if v <= 0 then v = 0.01 end
    if v > 1 then v = 1 end
    ent.set(e, "follow", v)
  end
end

function Camera.update(self: any, e: number, dt: number)
  local target = ent.get(e, "target")
  if type(target) ~= "number" or not ent.alive(target) then return end
  local tx, ty = ent.pos(target)
  local cx, cy = ent.pos(e)
  local f = ent.get(e, "follow") or 0.15
  ent.set_pos(e, cx + (tx - cx) * f, cy + (ty - cy) * f)
end

return Camera