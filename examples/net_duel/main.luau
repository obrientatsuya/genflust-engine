--!strict
-- Jogo de referência 1v1 do netcode (ENG-12-12). Sem estado mutável de
-- topo/closure: todo estado persistente fica em props e no self dos
-- controladores (coberto pelo snapshot v2).
function load()
end

function update(dt: number)
end

function draw()
  gfx.clear(1)
  gfx.rectb(0, 0, 320, 180, 7)
  for _, e in ipairs(ent.each("duelist")) do
    local x, y = ent.pos(e)
    local p = ent.get(e, "player") or 0
    local c = if p == 0 then 11 else 8
    gfx.rect(math.floor(x), math.floor(y), 8, 8, c)
    local score = ent.get(e, "score") or 0
    gfx.text(tostring(score), math.floor(x), math.floor(y) - 8, c)
  end
  gfx.text("net duel", 8, 8, 7)
end
