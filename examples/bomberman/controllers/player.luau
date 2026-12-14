--!strict
-- Controlador do jogador: grid, bomba, coleta e morte por mensagem.
local TILE = 14
local OX = 69
local OY = 24

local Player = {}

local function pos_of(e: number): (number, number)
  return ent.get(e, "gx") or 1, ent.get(e, "gy") or 1
end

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

local function sync_hud(e: number)
  local game = ent.each("game")[1]
  if game then
    ent.set(game, "bombs", ent.get(e, "bombs") or 1)
    ent.set(game, "range", ent.get(e, "range") or 2)
  end
end

function Player.load(self: any, e: number)
  self.move = 0
  sync_hud(e)
end

local function try_move(self: any, e: number, dx: number, dy: number)
  local x, y = pos_of(e)
  local nx, ny = x + dx, y + dy
  if not phys.sweep(e, dx * TILE, dy * TILE) or blocked(nx, ny) then
    return
  end
  self.moving = true
  self.tx = nx
  self.ty = ny
  ent.set_vel(e, dx * TILE * 60, dy * TILE * 60)
end

function Player.update(self: any, e: number, dt: number)
  if ent.get(e, "alive") == 0 then
    return
  end
  if self.moving then
    local px, py = ent.pos(e)
    local tx = OX + (self.tx - 1) * TILE
    local ty = OY + (self.ty - 1) * TILE
    ent.set_vel(e, 0, 0)
    if math.abs(px - tx) < 0.51 and math.abs(py - ty) < 0.51 then
      ent.set(e, "gx", self.tx)
      ent.set(e, "gy", self.ty)
      ent.set_pos(e, tx, ty)
    end
    self.moving = false
    self.move = 7
    return
  end
  self.move = (self.move or 0) - 1
  if self.move <= 0 then
    if input.down("left") then
      try_move(self, e, -1, 0)
    elseif input.down("right") then
      try_move(self, e, 1, 0)
    elseif input.down("up") then
      try_move(self, e, 0, -1)
    elseif input.down("down") then
      try_move(self, e, 0, 1)
    end
  end
  local x, y = pos_of(e)
  if input.pressed("bomb") then
    local capacity = ent.get(e, "bombs") or 1
    if #ent.each("bomb") < capacity and not blocked(x, y) then
      local px, py = ent.pos(e)
      local b = ent.spawn("bomb", px, py)
      ent.set(b, "gx", x)
      ent.set(b, "gy", y)
      ent.set(b, "range", ent.get(e, "range") or 2)
    end
  end
  if input.pressed("restart") then
    scene.load("level1")
  end
end

function Player.on_message(self: any, e: number, name: string, payload: any)
  if name == "collect" then
    local kind = payload.kind
    if kind == 1 then
      ent.set(e, "range", (ent.get(e, "range") or 2) + 1)
    else
      ent.set(e, "bombs", (ent.get(e, "bombs") or 1) + 1)
    end
    sync_hud(e)
    evt.emit("collected", { kind = kind })
  elseif name == "damage" then
    if ent.get(e, "alive") ~= 0 then
      ent.set(e, "alive", 0)
      evt.emit("player_died", {})
    end
  end
end

function Player.unload(self: any, e: number)
  self.move = 0
  scene.set("last_player", e)
end

return Player
