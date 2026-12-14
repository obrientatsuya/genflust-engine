--!strict
-- Cenário: explosão em cruz destrói bloco, mata inimigo, para em parede e
-- encadeia outra bomba.
local spawned = false

local function at(tag: string, x: number, y: number): number?
  for _, e in ipairs(ent.each(tag)) do
    if ent.get(e, "gx") == x and ent.get(e, "gy") == y then
      return e
    end
  end
  return nil
end

local function kill_at(tag: string, x: number, y: number)
  local e = at(tag, x, y)
  if e then
    ent.kill(e)
  end
end

function test_update(frame: number)
  if frame ~= 0 or spawned then
    return
  end
  spawned = true
  local player = ent.each("player")[1]
  local px, py = ent.pos(player)
  kill_at("brick", 3, 2)
  kill_at("brick", 2, 4)
  kill_at("wall", 2, 4)
  kill_at("bomb", 3, 2)
  local brick = ent.spawn("brick", 69 + 2 * 14, 24 + 1 * 14)
  ent.set(brick, "gx", 3)
  ent.set(brick, "gy", 2)
  kill_at("enemy", 2, 3)
  local enemy = ent.spawn("enemy", 69 + 1 * 14, 24 + 2 * 14)
  ent.set(enemy, "gx", 2)
  ent.set(enemy, "gy", 3)
  ent.set(enemy, "alive", 1)
  local first = ent.spawn("bomb", px, py)
  ent.set(first, "gx", 2)
  ent.set(first, "gy", 2)
  ent.set(first, "timer", 1)
  ent.set(first, "range", 2)
  local second = ent.spawn("bomb", 69 + 1 * 14, 24 + 3 * 14)
  ent.set(second, "gx", 2)
  ent.set(second, "gy", 4)
  ent.set(second, "timer", 90)
  ent.set(second, "range", 1)
end

function test()
  assert(at("brick", 3, 2) == nil, "bloco destruído pela explosão")
  local enemy = at("enemy", 2, 3)
  assert(enemy == nil or ent.get(enemy, "alive") == 0, "inimigo morto")
  assert(at("wall", 1, 2) ~= nil, "parede rígida permanece")
  assert(#ent.each("bomb") == 0, "explosão encadeou a segunda bomba")
end
