--!strict
-- Equipment kit (ENG-06-14): equips items through attach/detach, never inheritance.
local Equipment = {}

function Equipment.on_message(self: any, e: number, name: string, payload: any)
  if type(payload) ~= "table" then return end
  if name == "equip" and type(payload.item) == "number" and ent.alive(payload.item) then
    local item = payload.item
    local old = ent.get(e, "equipped")
    if type(old) == "number" and old > 0 and old ~= item and ent.alive(old) then
      pcall(function() ent.detach(old) end)
      ent.set(old, "equipped", 0)
    end
    local socket = type(payload.socket) == "string" and payload.socket or nil
    local ok = pcall(function() ent.attach(item, e, socket, { align = true }) end)
    if ok then
      ent.set(e, "equipped", item)
      ent.set(item, "equipped", 1)
      if type(payload.bonus) == "number" then ent.set(e, "bonus", payload.bonus) end
      evt.emit("equipped", { entity = e, item = item })
    end
  elseif name == "unequip" then
    local item = ent.get(e, "equipped")
    if type(item) == "number" and item > 0 and ent.alive(item) then
      pcall(function() ent.detach(item) end)
      ent.set(item, "equipped", 0)
    end
    ent.set(e, "equipped", 0)
    ent.set(e, "bonus", 0)
  end
end

return Equipment