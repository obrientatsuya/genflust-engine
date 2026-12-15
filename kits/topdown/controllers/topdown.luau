--!strict
-- Controle de referência do kit topdown.
local M = {}

function M.update(self, e: number, dt: number)
  local x, y = ent.pos(e)
  local vx = input.axis("left", "right") * 70 * dt
  local vy = input.axis("up", "down") * 70 * dt
  if phys.sweep(e, vx, vy) then
    ent.set_pos(e, x + vx, y + vy)
  end
end

return M
