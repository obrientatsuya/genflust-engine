--!strict
-- Inimigo simples: patrulha determinística por rnd e mata por contato.
local TILE = 14
local OX = 69
local OY = 24

local Enemy = {}

local function at(tag: string, x: number, y: number): number?
  for _, e in ipairs(ent.each(tag)) do
    if ent.get(e, "gx") == x and ent.get(e, "gy") == y then
      return e
    end
  end
  return nil
end

local function blocked(x: number, y: number): boolean
  return at("wall", x, y) ~= nil or at("brick", x, y) ~= nil or at("bomb", x, y) ~= nil
end

function Enemy.load(self: any, e: number)
  self.t = 0
end

function Enemy.update(self: any, e: number, dt: number)
  if ent.get(e, "alive") == 0 then
    return
  end
  self.t = (self.t or 0) + 1
  if self.t < 24 then
    return
  end
  self.t = 0
  local x = ent.get(e, "gx") or 1
  local y = ent.get(e, "gy") or 1
  local dirs = { { 1, 0 }, { -1, 0 }, { 0, 1 }, { 0, -1 } }
  local dir = dirs[rnd(4) + 1]
  local nx, ny = x + dir[1], y + dir[2]
  if not blocked(nx, ny) and phys.sweep(e, dir[1] * TILE, dir[2] * TILE) then
    ent.set(e, "gx", nx)
    ent.set(e, "gy", ny)
    ent.set_pos(e, OX + (nx - 1) * TILE, OY + (ny - 1) * TILE)
    x, y = nx, ny
  end
  local player = ent.each("player")[1]
  if player and ent.get(player, "alive") ~= 0 then
    local px = ent.get(player, "gx")
    local py = ent.get(player, "gy")
    if px == x and py == y then
      msg.send(player, "damage", {})
    end
  end
end

function Enemy.unload(self: any, e: number)
  self.t = 0
end

return Enemy
