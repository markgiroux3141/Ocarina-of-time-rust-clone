-- What a script has: `me`, `link` and `world`. Anything asked of the game is a yield, which the game
-- answers before it goes on (kit_script::Script::update); a number instead waits that many updates.
-- `ask` puts what's wrong with a question on the script's own line, two calls up.

local yield = coroutine.yield
local UPDATES = 20 -- a second

local function ask(name, ...)
	local ok, answer = yield(name, ...)
	if not ok then
		error(answer, 3)
	end
	return answer
end

function wait(seconds)
	yield(math.max(1, math.round((seconds or 0) * UPDATES)))
end

function wait_until(holds)
	while not holds() do
		yield(1)
	end
end

me, link, world = { values = VALUES }, {}, {}

-- `me.pos()` for `me:pos()` is the commonest slip there is.
local function colon(self, of, whole)
	if self ~= of then
		error(`write {whole}(...), with a colon`, 3)
	end
end

local function methods(of, called, names, prefix)
	for _, name in names do
		of[name] = function(self, ...)
			colon(self, of, `{called}:{name}`)
			return ask(prefix .. name, ...)
		end
	end
end

methods(me, "me", { "pos", "home", "facing", "put", "face", "near_link", "link_distance", "play", "sound", "hum", "show", "scale", "tilt", "fade", "look", "joint", "note", "button", "effect", "link_on", "drop", "remove", "get", "set", "path", "seen", "sees_link", "guard", "lie_low", "body", "health", "heal" }, "")
methods(link, "link", { "pos", "facing", "shield", "hurt", "take", "pay" }, "link_")

for _, name in { "get", "set", "is", "sound", "where", "shake", "watch", "dark", "music" } do
	world[name] = function(...)
		if ... == world then
			error(`write world.{name}(...), with a dot`, 2)
		end
		return ask("world_" .. name, ...)
	end
end

function me:play_once(name, fast)
	colon(self, me, "me:play_once")
	ask("play_once", name, fast)
	repeat
		yield(1)
	until ask("played")
end

-- The same without waiting for it.
function me:begin(name, fast)
	colon(self, me, "me:begin")
	ask("play_once", name, fast)
end

-- Says the words, and waits until Link has read them. One at a time.
local function say(words, answers)
	while true do
		local ok, begun = yield("say", words, answers)
		if not ok then
			error(begun, 3)
		end
		if begun then
			break
		end
		yield(1)
	end
	while true do
		yield(1)
		local answer = ask("said")
		if answer then
			return answer
		end
	end
end

function me:say(words)
	colon(self, me, "me:say")
	say(words)
end

function me:ask(words, answers)
	colon(self, me, "me:ask")
	return say(words, answers or {})
end

-- Gives back "hit", "blocked" or "missed", once that's known. `each` is run in every update until then: to go on moving.
function me:strike(reach, wide, seconds, hearts, how, each)
	colon(self, me, "me:strike")
	ask("strike", reach, wide, seconds, hearts, how)
	while true do
		if each then
			each()
		end
		yield(1)
		local landed = ask("landed")
		if landed then
			return landed
		end
	end
end

function me:give(item)
	colon(self, me, "me:give")
	while not ask("give", item) do
		yield(1)
	end
	repeat
		yield(1)
	until ask("given")
end

-- Beside it Link can take out his ocarina and be shown a song; waits until he knows it.
function me:teach(song, near)
	colon(self, me, "me:teach")
	while not ask("teach", song, near) do
		yield(1)
	end
end

-- The place is left once the screen is dark: nothing after this runs.
function link:go_to(way, fade)
	colon(self, link, "link:go_to")
	while not ask("link_go_to", way, fade) do
		yield(1)
	end
	while true do
		yield(1)
	end
end

function me:turn_to(where, speed)
	colon(self, me, "me:turn_to")
	while ask("turn", where, (speed or 180) / UPDATES) ~= 0 do
		yield(1)
	end
end

local function go(there, speed, turning)
	local nearest, stuck = math.huge, 0
	while true do
		if turning then
			local ok, wrong = yield("turn", there, 360 / UPDATES)
			if not ok then
				error(wrong, 3)
			end
		end
		local ok, left = yield("step", there, (speed or 60) / UPDATES)
		if not ok then
			error(left, 3)
		end
		if left == 0 then
			return true
		end
		stuck = if left < nearest - 0.01 then 0 else stuck + 1
		nearest = math.min(nearest, left)
		if stuck > UPDATES then
			return false
		end
		yield(1)
	end
end

function me:go_to(there, speed)
	colon(self, me, "me:go_to")
	return go(there, speed, false)
end

function me:walk_to(there, speed)
	colon(self, me, "me:walk_to")
	return go(there, speed, true)
end

-- As far as it gets in one update; gives back how far it still is.
function me:step_to(there, speed, turn)
	colon(self, me, "me:step_to")
	ask("turn", there, (turn or 360) / UPDATES)
	return ask("step", there, (speed or 60) / UPDATES)
end

-- A script inside a script couldn't be answered.
coroutine, VALUES = nil, nil
