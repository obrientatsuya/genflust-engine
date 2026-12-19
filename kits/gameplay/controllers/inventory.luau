--!strict
-- Inventory kit (ENG-06-14): item entities attach to owner; scalar counters in props.
local Inventory = {}

function Inventory.on_message(self: any, e: number, name: string, payload: any)
  if type(payload) ~= "table" then return end
  local item = payload.item
  if name == "collect" and type(item) == "number" and ent.alive(item) then
    local ok = pcall(function() ent.attach(item, e) end)
    if ok then
      ent.set(item, "owner", e)
      ent.set(item, "held", 1)
      ent.set(e, "items", (ent.get(e, "items") or 0) + 1)
    end
  elseif name == "drop" and type(item) == "number" and ent.alive(item) then
    local ok = pcall(function() ent.detach(item) end)
    if ok then
      ent.set(item, "owner", 0)
      ent.set(item, "held", 0)
      local count = (ent.get(e, "items") or 0) - 1
      ent.set(e, "items", count < 0 and 0 or count)
    end
  end
end

return Inventory