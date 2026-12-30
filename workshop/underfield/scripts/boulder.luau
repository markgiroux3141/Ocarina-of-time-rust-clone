-- lies above the cave until its prop is gone; then it falls on what bars the way, and on into the quarry
local function roll(me, from, to, high, seconds, turned, turns)
	local n = math.max(1, math.floor(seconds * 20))
	for i = 1, n do
		local t = i / n
		me:put(from + (to - from) * t + vector.create(0, high * 4 * t * (1 - t), 0))
		me:tilt(turned + turns * 360 * t, 0)
		me:hum("NA_SE_EV_ROCK_SLIDE")
		if me:near_link(95) then link:hurt(0.5) end
		wait()
	end
end
function on_start(me)
	local v = me.values
	local p = function(n) return vector.create(v[n .. "x"], v[n .. "y"], v[n .. "z"]) end
	local pile, edge, low = p("a"), p("b"), p("c")
	if me:get("on") == 1 then me:put(low) return end
	wait_until(function() return world.is(v.falls) end)
	-- the prop goes, and for a moment nothing happens
	world.watch(p("e"), p("l"), 1.7)
	wait(0.55)
	for i = 1, 14 do
		me:tilt(math.sin(i * 1.9) * 2.2 + i * 0.5, 0)
		me:hum("NA_SE_EV_ROCK_SLIDE")
		wait()
	end
	local from, t = me:home(), 0
	while t < 1 do
		t = math.min(1, t + 0.012 + t * 0.13)
		if t > 0.12 then world.watch(p("f"), p("m"), 3.6) end
		me:put(from + (pile - from) * vector.create(math.min(1, t * 1.6), t, math.min(1, t * 1.6)))
		me:tilt(7 + t * 200, 0)
		me:hum("NA_SE_EV_ROCK_SLIDE")
		wait()
	end
	world.shake(9, 0.8)
	world.sound("NA_SE_EV_WALL_BROKEN")
	me:set("on", true)
	for i = -1, 1 do me:effect("dust", pile + vector.create(i * 60, -20 + 40 * math.abs(i), i * 30), 3) end
	roll(me, pile, edge, 26, 0.9, 207, 1)
	roll(me, edge, low, 40, 1.1, 207, 2)
	world.shake(5, 0.4)
	me:sound("NA_SE_EV_BOMB_BOUND")
	me:effect("dust", low - vector.create(0, 40, 0), 3)
	wait(0.7)
	world.sound("NA_SE_SY_CORRECT_CHIME")
end
