--!strict
-- Gerado por genflust schema (fonte única R14); não edite à mão.
export type EntityId = number
export type Payload = { [string]: boolean | number | string }

declare ent: {
    new: (tag: string, x: number?, y: number?) -> EntityId,
    spawn: (preset: string, x: number?, y: number?) -> EntityId,
    each: (tag: string) -> EntityId[],
    kill: (e: number) -> (),
    pos: (e: number) -> (number, number),
    set_vel: (e: number, vx: number, vy: number) -> (),
    set_pos: (e: number, x: number, y: number) -> (),
    get: (e: number, key: string) -> boolean|number|string|nil,
    set: (e: number, key: string, value: { [string]: any }) -> (),
    props: (e: number) -> { [string]: any },
    has: (e: number, componente: string) -> boolean,
    alive: (e: number) -> boolean,
    attach: (child: number, parent: number, socket: string?, opts: { [string]: any }?) -> (),
    detach: (child: number) -> (),
    controller: (e: number, nome: string, eventos: { [string]: any }?) -> (),
}
declare evt: {
    emit: (name: string, payload: { [string]: any }?) -> (),
}
declare gfx: {
    clear: (c: number) -> (),
    rect: (x: number, y: number, w: number, h: number, c: number) -> (),
    rectb: (x: number, y: number, w: number, h: number, c: number) -> (),
    spr: (name: string, x: number, y: number, flipx: boolean?, flipy: boolean?) -> (),
    tilemap: (name: string, x: number, y: number) -> (),
    anim: (name: string, animation: string, tick: number, x: number, y: number) -> (),
    text: (s: string, x: number, y: number, c: number) -> (),
    cam: (x: number, y: number) -> (),
}
declare input: {
    down: (nome: string) -> boolean,
    pressed: (nome: string) -> boolean,
    released: (nome: string) -> boolean,
    axis: (neg: string, pos: string) -> number,
    queue: (key: string, down: boolean) -> (),
}
declare juice: {
    shake: (amp: number, t: number) -> (),
    hitstop: (t: number) -> (),
    tween: (e: number, key: string, to: number, t: number, ease: string?) -> (),
    squash: (e: number, sx: number, sy: number) -> (),
    burst: (x: number, y: number, kind: string, n: number) -> (),
    fx: (name: string, x: number, y: number) -> (),
    trail: (e: number, color: number, t: number) -> (),
    number: (x: number, y: number, text: string, color: number?) -> (),
}
declare msg: {
    send: (target: number, name: string, payload: { [string]: any }?) -> (),
}
declare nav: {
    path: (map: string, sx: number, sy: number, tx: number, ty: number, max_nodes: number?) -> {x:number,y:number}[],
    path_many: (map: string, requests: { [string]: any }, max_nodes: number?) -> table,
}
declare phys: {
    overlap: (a: number, b: number) -> boolean,
    sweep: (e: number, dx: number, dy: number) -> boolean,
    raycast: (x: number, y: number, dx: number, dy: number, max_dist: number) -> EntityId[],
    tile_solid: (map: string, x: number, y: number) -> boolean,
}
declare scene: {
    load: (name: string) -> (),
    set: (key: string, value: { [string]: any }) -> (),
    get: (key: string) -> any,
}
declare snd: {
    play: (name: string, vol: number?, channel: string?) -> (),
    play_source: (e: number) -> (),
}
declare function rnd(n: number): number
