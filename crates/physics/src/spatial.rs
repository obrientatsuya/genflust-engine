//! Incremental spatial hash and deterministic raycast queries (ENG-06-04).
//! Cells are fixed 32px; only solids that moved/added/removed are re-indexed.
use std::collections::BTreeMap;

use ecs::{Collider, EntityId, Transform, World};
use math::{FRAC_BITS, Fixed, Raw};

pub const CELL_CELLS: i32 = 32;

#[allow(clippy::unnecessary_cast)]
fn cell(value: Fixed) -> i32 {
    let divisor = Raw::from(CELL_CELLS) << FRAC_BITS;
    value.to_bits().div_euclid(divisor) as i32
}

fn cells_of(t: Transform, c: Collider) -> ((i32, i32), (i32, i32)) {
    let x1 = cell(t.x + c.w - Fixed::from_bits(1));
    let y1 = cell(t.y + c.h - Fixed::from_bits(1));
    (
        (cell(t.x), cell(t.y)),
        (x1.max(cell(t.x)), y1.max(cell(t.y))),
    )
}

#[derive(Debug, Clone)]
struct Entry {
    transform: Transform,
    collider: Collider,
}

/// Deterministic spatial hash (BTreeMap cells, stable entity order).
#[derive(Debug, Default)]
pub struct SpatialHash {
    cells: BTreeMap<(i32, i32), Vec<EntityId>>,
    entries: BTreeMap<u64, Entry>,
}

impl SpatialHash {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_world(world: &World) -> Self {
        let mut hash = Self::new();
        hash.sync(world);
        hash
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn cells_len(&self) -> usize {
        self.cells.len()
    }

    /// Updates only moved/added solids and removes dead ones; returns changes.
    pub fn sync(&mut self, world: &World) -> usize {
        let active = world.active();
        let mut current: Vec<EntityId> = Vec::new();
        for id in &active {
            if let (Ok(collider), Ok(_)) = (world.collider(*id), world.transform(*id))
                && collider.solid
            {
                current.push(*id);
            }
        }
        let stale: Vec<u64> = self
            .entries
            .keys()
            .copied()
            .filter(|raw| !current.iter().any(|id| id.raw() == *raw))
            .collect();
        for raw in stale {
            self.remove(EntityId::from_raw(raw));
        }
        let mut changed = 0;
        for id in current {
            let (Ok(t), Ok(c)) = (world.transform(id), world.collider(id)) else {
                continue;
            };
            if self
                .entries
                .get(&id.raw())
                .is_some_and(|e| e.transform == t && e.collider == c)
            {
                continue;
            }
            self.remove(id);
            let (c0, c1) = cells_of(t, c);
            for cx in c0.0..=c1.0 {
                for cy in c0.1..=c1.1 {
                    self.cells.entry((cx, cy)).or_default().push(id);
                }
            }
            self.entries.insert(
                id.raw(),
                Entry {
                    transform: t,
                    collider: c,
                },
            );
            changed += 1;
        }
        changed
    }

    pub fn remove(&mut self, id: EntityId) {
        if self.entries.remove(&id.raw()).is_none() {
            return;
        }
        for list in self.cells.values_mut() {
            list.retain(|e| *e != id);
        }
        self.cells.retain(|_, list| !list.is_empty());
    }

    /// Returns unique candidate solids intersecting the AABB, sorted by raw id.
    pub fn query(&self, x: Fixed, y: Fixed, w: Fixed, h: Fixed, out: &mut Vec<EntityId>) {
        out.clear();
        if w <= Fixed::ZERO || h <= Fixed::ZERO {
            return;
        }
        let a = cells_of(Transform { x, y }, Collider { w, h, solid: true });
        for cx in a.0.0..=a.1.0 {
            for cy in a.0.1..=a.1.1 {
                if let Some(list) = self.cells.get(&(cx, cy)) {
                    out.extend(list.iter().copied());
                }
            }
        }
        out.sort_by_key(|id| id.raw());
        out.dedup();
    }

    pub fn body(&self, id: EntityId) -> Option<(Transform, Collider)> {
        self.entries
            .get(&id.raw())
            .map(|e| (e.transform, e.collider))
    }
}

/// Deterministic ray hit (distance then raw id order).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RayHit {
    pub entity: EntityId,
    pub x: Fixed,
    pub y: Fixed,
    pub distance: Fixed,
}

/// All solid hits of a ray `origin + t * direction` up to `max_dist`.
pub fn raycast_all(
    world: &World,
    ox: Fixed,
    oy: Fixed,
    dx: Fixed,
    dy: Fixed,
    max_dist: Fixed,
) -> Vec<RayHit> {
    if max_dist <= Fixed::ZERO || (dx == Fixed::ZERO && dy == Fixed::ZERO) {
        return Vec::new();
    }
    let len = (dx * dx + dy * dy).sqrt();
    if len <= Fixed::ZERO {
        return Vec::new();
    }
    let ndx = dx / len;
    let ndy = dy / len;
    let ex = ox + ndx * max_dist;
    let ey = oy + ndy * max_dist;
    let min_x = ox.min(ex);
    let max_x = ox.max(ex);
    let min_y = oy.min(ey);
    let max_y = oy.max(ey);
    let index = SpatialHash::from_world(world);
    let mut candidates = Vec::new();
    index.query(
        min_x,
        min_y,
        max_x - min_x + Fixed::from_bits(1),
        max_y - min_y + Fixed::from_bits(1),
        &mut candidates,
    );
    let mut hits = Vec::new();
    for id in candidates {
        let Some((t, c)) = index.body(id) else {
            continue;
        };
        if let Some(dist) = ray_aabb(ox, oy, ndx, ndy, max_dist, t, c) {
            hits.push(RayHit {
                entity: id,
                x: ox + ndx * dist,
                y: oy + ndy * dist,
                distance: dist,
            });
        }
    }
    hits.sort_by(|a, b| {
        a.distance
            .cmp(&b.distance)
            .then_with(|| a.entity.raw().cmp(&b.entity.raw()))
    });
    hits
}

/// Nearest hit helper used by gameplay queries.
pub fn raycast(
    world: &World,
    ox: Fixed,
    oy: Fixed,
    dx: Fixed,
    dy: Fixed,
    max_dist: Fixed,
) -> Option<RayHit> {
    raycast_all(world, ox, oy, dx, dy, max_dist)
        .into_iter()
        .next()
}

fn ray_aabb(
    ox: Fixed,
    oy: Fixed,
    dx: Fixed,
    dy: Fixed,
    max_dist: Fixed,
    t: Transform,
    c: Collider,
) -> Option<Fixed> {
    let min_x = t.x;
    let max_x = t.x + c.w;
    let min_y = t.y;
    let max_y = t.y + c.h;
    let mut tmin = Fixed::ZERO;
    let mut tmax = max_dist;
    for (o, d, lo, hi) in [(ox, dx, min_x, max_x), (oy, dy, min_y, max_y)] {
        if d == Fixed::ZERO {
            if o < lo || o > hi {
                return None;
            }
            continue;
        }
        let mut t1 = (lo - o) / d;
        let mut t2 = (hi - o) / d;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
        }
        if t1 > tmin {
            tmin = t1;
        }
        if t2 < tmax {
            tmax = t2;
        }
        if tmin > tmax {
            return None;
        }
    }
    Some(tmin)
}

/// Query overlapping solids for a rectangle, sorted by raw id (stable ties).
pub fn query_overlaps(world: &World, x: Fixed, y: Fixed, w: Fixed, h: Fixed) -> Vec<EntityId> {
    let index = SpatialHash::from_world(world);
    let mut out = Vec::new();
    index.query(x, y, w, h, &mut out);
    out.retain(|id| {
        let Some((t, c)) = index.body(*id) else {
            return false;
        };
        t.x < x + w && t.x + c.w > x && t.y < y + h && t.y + c.h > y
    });
    out
}
