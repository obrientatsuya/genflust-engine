--!strict
-- Explosão visual: TTL curto e remoção sem deixar entidade órfã.
local Explosion = {}

function Explosion.load(self: any, e: number)
  self.life = ent.get(e, "ttl") or 14
end

function Explosion.update(self: any, e: number, dt: number)
  self.life = (self.life or 14) - 1
  if self.life <= 0 then
    ent.kill(e)
  end
end

return Explosion
