-- the lid of the Whorl: it wants to wind open, and ropes hold it. With each that's cut (`locks`, conditions with a comma between) it gives a
-- little and is held again; after the last it winds round and goes down into the ground, like the lids inside. ex.. from where one sees it, lx.. towards what
local v = me.values
local home

local function look(seconds)
	world.watch(vector.create(v.ex, v.ey, v.ez), vector.create(v.lx, v.ly, v.lz), seconds)
end
local function wind(from, to, n)
	for i = 1, n do
		local k = i / n
		me:hum("NA_SE_EV_ROCK_SLIDE")
		me:tilt(0, from + (to - from) * k * k * (3 - 2 * k))
		wait()
	end
end

function on_start(me)
	home = me:home()
	local down = home - vector.create(0, v.down, 0)
	if me:get("on") == 1 then
		me:put(down)
		me:show(false)
		return
	end
	local locks = {}
	for l in string.gmatch(v.locks, "[^,]+") do table.insert(locks, l) end
	local function cut()
		local n = 0
		for _, l in locks do
			if world.is(l) then n += 1 end
		end
		return n
	end
	local known = cut()
	local turned = known * 16
	me:tilt(0, turned)
	while known < #locks do
		wait_until(function() return cut() > known end)
		known += 1
		if known < #locks then
			look(3)
			wait(0.5)
			world.shake(2, 0.9)
			wind(turned, turned + 19, 16)
			-- the other rope takes it
			me:sound("NA_SE_EV_STONE_BOUND")
			for i = 1, 10 do
				me:tilt(0, turned + 16 + 3 * math.cos(i * 1.4) * (1 - i / 10))
				wait()
			end
			turned += 16
			me:tilt(0, turned)
		end
	end
	look(5.6)
	wait(0.7)
	world.sound("NA_SE_SY_CORRECT_CHIME")
	world.shake(3, 3.4)
	local k = 0
	while k < 1 do
		k = math.min(1, k + 0.0145)
		-- it turns on the spot before it goes
		local s = math.max(0, (k - 0.3) / 0.7)
		me:hum("NA_SE_EV_ROCK_SLIDE")
		me:tilt(0, turned + 230 * k * k * (3 - 2 * k))
		me:put(home - vector.create(0, v.down * s * s * (3 - 2 * s), 0))
		if k > 0.3 and math.floor(k * 69) % 6 == 0 then
			me:effect("dust", home + vector.create(0, 14 - 90, math.random(-60, 60)), 1)
		end
		wait()
	end
	me:sound("NA_SE_EV_STONE_BOUND")
	me:set("on", true)
	me:show(false)
end
