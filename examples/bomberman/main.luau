--!strict
-- Bomberman mínimo e determinístico: grid, bombas, explosões, inimigos e power-ups.

local TILE = 14
local COLS = 13
local ROWS = 11
local OX = 69
local OY = 24

type Bomb = { x: number, y: number, t: number, range: number }
type Enemy = { x: number, y: number, t: number, alive: boolean }
type Player = { x: number, y: number, bombs: number, range: number, move: number }

local grid: { { number } } = {}
local bombs: { Bomb } = {}
local enemies: { Enemy } = {}
local blast: { [string]: number } = {}
local powerups: { [string]: string } = {}
local player: Player = { x = 2, y = 2, bombs = 1, range = 2, move = 0 }
local exit_open = false
local tick = 0
local state = "play"
local message = ""
local message_t = 0

local function key(x: number, y: number): string
	return x .. ":" .. y
end

local function inside(x: number, y: number): boolean
	return x >= 1 and y >= 1 and x <= COLS and y <= ROWS
end

local function cell(x: number, y: number): number
	if not inside(x, y) then
		return 1
	end
	return grid[y][x]
end

local function bomb_at(x: number, y: number): boolean
	for _, bomb in ipairs(bombs) do
		if bomb.x == x and bomb.y == y then
			return true
		end
	end
	return false
end

local function clear_area(cx: number, cy: number)
	for y = cy - 1, cy + 1 do
		for x = cx - 1, cx + 1 do
			if inside(x, y) and cell(x, y) ~= 1 then
				grid[y][x] = 0
			end
		end
	end
end

local function reset()
	grid = {}
	for y = 1, ROWS do
		grid[y] = {}
		for x = 1, COLS do
			local border = x == 1 or y == 1 or x == COLS or y == ROWS
			local pillar = x % 2 == 0 and y % 2 == 0
			if border or pillar then
				grid[y][x] = 1
			elseif rnd(100) < 42 then
				grid[y][x] = 2
			else
				grid[y][x] = 0
			end
		end
	end
	grid[2][COLS - 2] = 3
	clear_area(2, 2)
	clear_area(COLS - 2, 2)
	clear_area(2, ROWS - 2)
	clear_area(COLS - 2, ROWS - 2)
	bombs = {}
	enemies = {
		{ x = 2, y = ROWS - 2, t = 0, alive = true },
		{ x = COLS - 2, y = 2, t = 0, alive = true },
		{ x = COLS - 2, y = ROWS - 2, t = 0, alive = true },
	}
	blast = {}
	powerups = {}
	player = { x = 2, y = 2, bombs = 1, range = 2, move = 0 }
	exit_open = false
	state = "play"
	message = "bombs: space"
	message_t = 90
end

local function can_enter(x: number, y: number): boolean
	if not inside(x, y) then
		return false
	end
	local c = cell(x, y)
	if c == 1 or c == 2 then
		return false
	end
	return not bomb_at(x, y)
end

local function player_at(x: number, y: number): boolean
	return player.x == x and player.y == y
end

local function damage(x: number, y: number)
	if state ~= "play" then
		return
	end
	if player_at(x, y) then
		state = "dead"
		message = "you died - R to retry"
		message_t = 90
	end
	for _, enemy in ipairs(enemies) do
		if enemy.alive and enemy.x == x and enemy.y == y then
			enemy.alive = false
		end
	end
end

local function add_blast(x: number, y: number)
	if not inside(x, y) then
		return
	end
	blast[key(x, y)] = 14
	damage(x, y)
end

local function find_bomb(x: number, y: number): Bomb?
	for _, bomb in ipairs(bombs) do
		if bomb.x == x and bomb.y == y then
			return bomb
		end
	end
	return nil
end

local function explode(bomb: Bomb)
	add_blast(bomb.x, bomb.y)
	for _, dir in ipairs({ { 1, 0 }, { -1, 0 }, { 0, 1 }, { 0, -1 } }) do
		for step = 1, bomb.range do
			local x = bomb.x + dir[1] * step
			local y = bomb.y + dir[2] * step
			local c = cell(x, y)
			if c == 1 then
				break
			end
			add_blast(x, y)
			if c == 2 then
				grid[y][x] = 0
				if rnd(100) < 25 then
					powerups[key(x, y)] = if rnd(2) == 0 then "bomb" else "range"
				end
				break
			end
			local other = find_bomb(x, y)
			if other then
				other.t = 0
			end
		end
	end
end

local function place_bomb()
	if state ~= "play" or #bombs >= player.bombs or bomb_at(player.x, player.y) then
		return
	end
	table.insert(bombs, { x = player.x, y = player.y, t = 90, range = player.range })
end

local function collect()
	local k = key(player.x, player.y)
	local item = powerups[k]
	if item == "bomb" then
		player.bombs += 1
		message = "extra bomb"
	elseif item == "range" then
		player.range += 1
		message = "fire +1"
	else
		return
	end
	powerups[k] = nil
	message_t = 60
end

local function step_player(dx: number, dy: number)
	local nx = player.x + dx
	local ny = player.y + dy
	if not can_enter(nx, ny) then
		return
	end
	player.x = nx
	player.y = ny
	collect()
	if cell(nx, ny) == 3 and exit_open then
		state = "won"
		message = "level clear - R to replay"
		message_t = 120
	end
end

local function update_bombs()
	while true do
		local found = false
		for i = #bombs, 1, -1 do
			local bomb = bombs[i]
			bomb.t -= 1
			if bomb.t <= 0 then
				table.remove(bombs, i)
				explode(bomb)
				found = true
				break
			end
		end
		if not found then
			break
		end
	end
	local expired: { string } = {}
	for k, ttl in pairs(blast) do
		blast[k] = ttl - 1
		if blast[k] <= 0 then
			table.insert(expired, k)
		end
	end
	for _, k in ipairs(expired) do
		blast[k] = nil
	end
end

local function update_enemies()
	local alive = 0
	for _, enemy in ipairs(enemies) do
		if enemy.alive then
			if blast[key(enemy.x, enemy.y)] then
				enemy.alive = false
			else
				enemy.t += 1
				if enemy.t >= 24 then
					enemy.t = 0
					local choices = {
						{ 1, 0 }, { -1, 0 }, { 0, 1 }, { 0, -1 },
					}
					local dir = choices[rnd(4) + 1]
					local nx = enemy.x + dir[1]
					local ny = enemy.y + dir[2]
					if can_enter(nx, ny) then
						enemy.x = nx
						enemy.y = ny
					end
					if player_at(enemy.x, enemy.y) then
						state = "dead"
						message = "enemy got you - R to retry"
						message_t = 90
					end
				end
			end
		end
		if enemy.alive then
			alive += 1
		end
	end
	if alive == 0 and not exit_open then
		exit_open = true
		message = "exit open - reach the green tile"
		message_t = 120
	end
end

local function draw_board()
	for y = 1, ROWS do
		for x = 1, COLS do
			local sx = OX + (x - 1) * TILE
			local sy = OY + (y - 1) * TILE
			local c = grid[y][x]
			if c == 1 then
				gfx.rect(sx, sy, TILE, TILE, 5)
				gfx.rectb(sx, sy, TILE, TILE, 6)
			elseif c == 2 then
				gfx.rect(sx, sy, TILE, TILE, 4)
				gfx.rectb(sx, sy, TILE, TILE, 9)
			elseif c == 3 then
				gfx.rect(sx + 2, sy + 2, TILE - 4, TILE - 4, if exit_open then 11 else 1)
			end
			local item = powerups[key(x, y)]
			if item then
				gfx.rect(sx + 4, sy + 4, 6, 6, if item == "bomb" then 12 else 10)
			end
		end
	end
end

local function draw_actors()
	for _, bomb in ipairs(bombs) do
		local sx = OX + (bomb.x - 1) * TILE + 2
		local sy = OY + (bomb.y - 1) * TILE + 2
		gfx.rect(sx, sy, TILE - 4, TILE - 4, if bomb.t < 20 then 8 else 0)
		gfx.rectb(sx, sy, TILE - 4, TILE - 4, 7)
	end
	for k in pairs(blast) do
		local x, y = k:match("(%d+):(%d+)")
		local bx = tonumber(x) or 1
		local by = tonumber(y) or 1
		local sx = OX + (bx - 1) * TILE + 1
		local sy = OY + (by - 1) * TILE + 1
		gfx.rect(sx, sy, TILE - 2, TILE - 2, 10)
		gfx.rect(sx + 3, sy + 3, TILE - 8, TILE - 8, 9)
	end
	for _, enemy in ipairs(enemies) do
		if enemy.alive then
			local sx = OX + (enemy.x - 1) * TILE + 3
			local sy = OY + (enemy.y - 1) * TILE + 3
			gfx.rect(sx, sy, TILE - 6, TILE - 6, 8)
			gfx.rect(sx + 2, sy + 2, 2, 2, 7)
		end
	end
	if state ~= "dead" then
		local sx = OX + (player.x - 1) * TILE + 3
		local sy = OY + (player.y - 1) * TILE + 3
		gfx.rect(sx, sy, TILE - 6, TILE - 6, 12)
		gfx.rect(sx + 3, sy + 3, 2, 2, 7)
	end
end

local function draw_hud()
	gfx.text(string.format("BOMB %d/%d  FIRE %d", player.bombs, #bombs, player.range), 4, 4, 7)
	gfx.text(string.format("t%d", tick), 276, 4, 13)
	if message_t > 0 then
		gfx.text(message, 4, 168, 7)
	end
	if state ~= "play" then
		gfx.rect(80, 76, 160, 28, 0)
		gfx.rectb(80, 76, 160, 28, 8)
		gfx.text(state == "won" and "YOU WIN" or "GAME OVER", 128, 84, 8)
	end
end

function load()
	reset()
end

function update(_dt: number)
	tick += 1
	if message_t > 0 then
		message_t -= 1
	end
	if input.pressed("restart") then
		reset()
		return
	end
	if state ~= "play" then
		if message_t <= 0 then
			reset()
		end
		return
	end
	if player.move > 0 then
		player.move -= 1
	end
	if player.move == 0 then
		if input.down("left") then
			step_player(-1, 0)
			player.move = 7
		elseif input.down("right") then
			step_player(1, 0)
			player.move = 7
		elseif input.down("up") then
			step_player(0, -1)
			player.move = 7
		elseif input.down("down") then
			step_player(0, 1)
			player.move = 7
		end
	end
	if input.pressed("bomb") then
		place_bomb()
	end
	update_bombs()
	update_enemies()
end

function draw()
	gfx.clear(0)
	draw_board()
	draw_actors()
	draw_hud()
end
