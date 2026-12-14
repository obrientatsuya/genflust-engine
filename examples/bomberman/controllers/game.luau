--!strict
-- Coordenador do nÃ­vel: explosÃµes em cruz, abertura da saÃ­da, vitÃ³ria/morte.
local TILE = 14
local OX = 69
local OY = 24
local COLS = 13
local ROWS = 11

local Game = {}

local function game(): number?
  return ent.each("game")[1]
end

local function player(): number?
  return ent.each("player")[1]
end

local function at(tag: string, x: number, y: number): number?
  for _, e in ipairs(ent.each(tag)) do
    if ent.get(e, "gx") == x and ent.get(e, "gy") == y then
      return e
    end
  end
  return nil
end

local function inside(x: number, y: number): boolean
  return x >= 1 and y >= 1 and x <= COLS and y <= ROWS
end

local function note(text: string, frames: number)
  local g = game()
  if g then
    ent.set(g, "message", text)
    ent.set(g, "message_t", frames)
  end
end

local function alive_enemies(): number
  local count = 0
  for _, e in ipairs(ent.each("enemy")) do
    if ent.get(e, "alive") ~= 0 then
      count += 1
    end
  end
  return count
end

local function clear_bricks(x: number, y: number)
  for _, b in ipairs(ent.each("brick")) do
    if ent.get(b, "gx") == x and ent.get(b, "gy") == y then
      ent.kill(b)
    end
  end
end

local function clear_wall(x: number, y: number)
  for _, w in ipairs(ent.each("wall")) do
    if ent.get(w, "gx") == x and ent.get(w, "gy") == y then
      ent.kill(w)
    end
  end
end

local function reset_board()
  for y = 1, ROWS do
    for x = 1, COLS do
      local border = x == 1 or y == 1 or x == COLS or y == ROWS
      local pillar = x % 2 == 0 and y % 2 == 0
      if border or pillar then
        local wall = ent.spawn("wall", OX + (x - 1) * TILE, OY + (y - 1) * TILE)
        ent.set(wall, "gx", x)
        ent.set(wall, "gy", y)
      elseif rnd(100) < 42 then
        local brick = ent.spawn("brick", OX + (x - 1) * TILE, OY + (y - 1) * TILE)
        ent.set(brick, "gx", x)
        ent.set(brick, "gy", y)
      end
    end
  end
  local clear = { { 2, 2 }, { COLS - 2, 2 }, { 2, ROWS - 2 }, { COLS - 2, ROWS - 2 } }
  for _, cell in ipairs(clear) do
    for y = cell[2] - 1, cell[2] + 1 do
      for x = cell[1] - 1, cell[1] + 1 do
        clear_bricks(x, y)
      end
    end
    clear_wall(cell[1], cell[2])
  end
  for _, e in ipairs(ent.each("exit")) do
    local gx = ent.get(e, "gx")
    local gy = ent.get(e, "gy")
    clear_bricks(gx, gy)
    clear_wall(gx, gy)
  end
end

local function spawn_powerup(x: number, y: number)
  if rnd(100) >= 25 then
    return
  end
  local e = ent.spawn("powerup", OX + (x - 1) * TILE, OY + (y - 1) * TILE)
  ent.set(e, "gx", x)
  ent.set(e, "gy", y)
  ent.set(e, "kind", rnd(2))
end

local function blast_cell(x: number, y: number): boolean
  local px = OX + (x - 1) * TILE
  local py = OY + (y - 1) * TILE
  local e = ent.spawn("explosion", px, py)
  ent.set(e, "gx", x)
  ent.set(e, "gy", y)
  local brick = at("brick", x, y)
  if brick then
    ent.kill(brick)
    spawn_powerup(x, y)
    return true
  end
  local enemy = at("enemy", x, y)
  if enemy and ent.get(enemy, "alive") ~= 0 then
    ent.set(enemy, "alive", 0)
    ent.kill(enemy)
    evt.emit("enemy_died", {})
  end
  local bomb = at("bomb", x, y)
  if bomb then
    ent.set(bomb, "timer", 0)
  end
  local p = player()
  if p and ent.get(p, "alive") ~= 0 and ent.get(p, "gx") == x and ent.get(p, "gy") == y then
    msg.send(p, "damage", {})
  end
  return false
end

local function explode(x: number, y: number, range: number)
  if not inside(x, y) then
    return
  end
  blast_cell(x, y)
  local dirs = { { 1, 0 }, { -1, 0 }, { 0, 1 }, { 0, -1 } }
  for _, dir in ipairs(dirs) do
    for step = 1, range do
      local cx = x + dir[1] * step
      local cy = y + dir[2] * step
      if not inside(cx, cy) or at("wall", cx, cy) then
        break
      end
      blast_cell(cx, cy)
      if at("brick", cx, cy) then
        break
      end
    end
  end
end

function Game.load(self: any, e: number)
  self.reload = 0
  self.won = 0
  reset_board()
  ent.set(e, "state", "play")
  ent.set(e, "message", "space: bomb")
  ent.set(e, "message_t", 90)
  ent.set(e, "tick", 0)
  local p = player()
  if p then
    ent.set(e, "bombs", ent.get(p, "bombs") or 1)
    ent.set(e, "range", ent.get(p, "range") or 2)
  end
end

function Game.update(self: any, e: number, dt: number)
  ent.set(e, "tick", (ent.get(e, "tick") or 0) + 1)
  local left = (ent.get(e, "message_t") or 0) - 1
  if left <= 0 then
    left = 0
    if ent.get(e, "message") ~= "" then
      ent.set(e, "message", "")
    end
  end
  ent.set(e, "message_t", left)
  local p = player()
  if p then
    ent.set(e, "bombs", ent.get(p, "bombs") or 1)
    ent.set(e, "range", ent.get(p, "range") or 2)
  end
  local state = ent.get(e, "state")
  if state == "dead" or state == "won" then
    self.reload = (self.reload or 0) - 1
    if self.reload <= 0 then
      scene.load("level1")
    end
  end
end

function Game.on_event(self: any, e: number, origin: number, name: string, payload: any)
  if name == "explosion" then
    explode(payload.x or 1, payload.y or 1, payload.range or 2)
  elseif name == "enemy_died" then
    if alive_enemies() == 0 then
      local exit = ent.each("exit")[1]
      if exit then
        ent.set(exit, "open", 1)
      end
      note("exit open", 120)
    end
  elseif name == "player_died" then
    ent.set(e, "state", "dead")
    self.reload = 90
    note("you died - R to retry", 90)
  elseif name == "win" then
    ent.set(e, "state", "won")
    self.reload = 120
    note("level clear", 120)
  elseif name == "collected" then
    if payload.kind == 1 then
      note("fire +1", 60)
    else
      note("extra bomb", 60)
    end
  end
end

return Game
