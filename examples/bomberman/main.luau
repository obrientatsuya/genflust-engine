--!strict
-- Bomberman da fase 3: a cena declara player/inimigos/saída/game; o
-- controlador `game` monta o grid e coordena bombas/explosões.
local TILE = 14

function load()
end

function update(dt: number)
end

local function rect_for(e: number, color: number, inset: number)
  local x, y = ent.pos(e)
  gfx.rect(math.floor(x) + inset, math.floor(y) + inset, TILE - inset * 2, TILE - inset * 2, color)
end

function draw()
  gfx.clear(0)
  for _, e in ipairs(ent.each("wall")) do
    rect_for(e, 5, 0)
    rect_for(e, 6, 1)
  end
  for _, e in ipairs(ent.each("brick")) do
    rect_for(e, 4, 0)
    rect_for(e, 9, 1)
  end
  for _, e in ipairs(ent.each("exit")) do
    local open = ent.get(e, "open") == 1
    rect_for(e, if open then 11 else 1, 2)
  end
  for _, e in ipairs(ent.each("powerup")) do
    local kind = ent.get(e, "kind")
    rect_for(e, if kind == 1 then 10 else 12, 4)
  end
  for _, e in ipairs(ent.each("bomb")) do
    local timer = ent.get(e, "timer") or 0
    rect_for(e, if timer < 20 then 9 else 8, 2)
  end
  for _, e in ipairs(ent.each("explosion")) do
    rect_for(e, 10, 1)
    rect_for(e, 9, 3)
  end
  for _, e in ipairs(ent.each("enemy")) do
    if ent.get(e, "alive") ~= 0 then
      rect_for(e, 8, 3)
    end
  end
  for _, e in ipairs(ent.each("player")) do
    if ent.get(e, "alive") ~= 0 then
      rect_for(e, 12, 3)
      rect_for(e, 7, 5)
    end
  end
  local game = ent.each("game")[1]
  if game then
    gfx.text(
      string.format("BOMB %d FIRE %d", ent.get(game, "bombs") or 0, ent.get(game, "range") or 0),
      4,
      4,
      7
    )
    gfx.text(string.format("t%d", ent.get(game, "tick") or 0), 276, 4, 13)
    local message = ent.get(game, "message") or ""
    if message ~= "" then
      gfx.text(message, 4, 168, 7)
    end
    local state = ent.get(game, "state") or "play"
    if state ~= "play" then
      gfx.rect(80, 76, 160, 28, 0)
      gfx.rectb(80, 76, 160, 28, 8)
      gfx.text(state == "won" and "YOU WIN" or "GAME OVER", 128, 84, 8)
    end
  end
end
