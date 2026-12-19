//! Deterministic bounded A* pathfinding over solid tile grids (ENG-06-07).
use std::cmp::Reverse;
use std::collections::BinaryHeap;

use api::EngineError;

use crate::tilemap::TileMap;

pub const DEFAULT_MAX_NODES: u32 = 4096;
pub const MAX_NODES_LIMIT: u32 = 65_536;

pub type NavRequest = ((i32, i32), (i32, i32));

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavGrid {
    pub width: u32,
    pub height: u32,
    pub solid: Vec<bool>,
}

impl NavGrid {
    pub fn from_map(map: &TileMap) -> Self {
        let mut solid = Vec::with_capacity(map.tiles.len());
        for cy in 0..map.height as i32 {
            for cx in 0..map.width as i32 {
                solid.push(map.is_solid(cx, cy));
            }
        }
        Self {
            width: map.width,
            height: map.height,
            solid,
        }
    }

    pub fn is_solid(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x as u32 >= self.width || y as u32 >= self.height {
            return true;
        }
        self.solid[(y as u32 * self.width + x as u32) as usize]
    }

    pub fn find_path(
        &self,
        start: (i32, i32),
        goal: (i32, i32),
        max_nodes: u32,
    ) -> Result<Vec<(i32, i32)>, EngineError> {
        let limit = max_nodes.clamp(1, MAX_NODES_LIMIT);
        if self.is_solid(start.0, start.1) || self.is_solid(goal.0, goal.1) {
            return Err(nav_err("start or goal is solid or out of bounds"));
        }
        if start == goal {
            return Ok(vec![start]);
        }
        let n = (self.width as usize) * (self.height as usize);
        let idx = |x: i32, y: i32| (y as usize) * (self.width as usize) + x as usize;
        let mut best = vec![u32::MAX; n];
        let mut came = vec![u32::MAX; n];
        let mut heap: BinaryHeap<Reverse<(u32, u32, i32, i32)>> = BinaryHeap::new();
        // (f, g, y, x) with Reverse -> smallest f, then smallest g? For stable
        // deterministic tie-break use (f, h, y, x) by putting y,x in tuple.
        best[idx(start.0, start.1)] = 0;
        heap.push(Reverse((h(start, goal), 0, start.1, start.0)));
        let mut expanded = 0u32;
        while let Some(Reverse((_f, g, y, x))) = heap.pop() {
            let cur = (x, y);
            if g != best[idx(x, y)] {
                continue;
            }
            if cur == goal {
                let mut path = vec![goal];
                let mut at = idx(goal.0, goal.1);
                while came[at] != u32::MAX {
                    at = came[at] as usize;
                    path.push((
                        (at as u32 % self.width) as i32,
                        (at as u32 / self.width) as i32,
                    ));
                }
                path.reverse();
                return Ok(path);
            }
            expanded += 1;
            if expanded > limit {
                return Err(EngineError::new(
                    "E173",
                    format!("pathfinding exceeded budget of {limit} expanded nodes"),
                    "raise max_nodes (up to 65536), shrink the map, or move the goal closer",
                ));
            }
            for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
                let nx = x + dx;
                let ny = y + dy;
                if self.is_solid(nx, ny) {
                    continue;
                }
                let ng = g.saturating_add(1);
                let ni = idx(nx, ny);
                if ng < best[ni] {
                    best[ni] = ng;
                    came[ni] = idx(x, y) as u32;
                    heap.push(Reverse((ng + h((nx, ny), goal), ng, ny, nx)));
                }
            }
        }
        Ok(Vec::new())
    }

    pub fn find_paths(
        &self,
        requests: &[NavRequest],
        max_nodes: u32,
    ) -> Result<Vec<Vec<(i32, i32)>>, EngineError> {
        requests
            .iter()
            .map(|(start, goal)| self.find_path(*start, *goal, max_nodes))
            .collect()
    }
}

fn h(a: (i32, i32), b: (i32, i32)) -> u32 {
    a.0.abs_diff(b.0).saturating_add(a.1.abs_diff(b.1))
}

fn nav_err(msg: &str) -> EngineError {
    EngineError::new(
        "E173",
        format!("navigation request invalid: {msg}"),
        "use tile coordinates inside the map and non-solid start/goal cells",
    )
}
