-- a shell's lid: its curl winds and it grinds down into the ground, once what it waits for has happened. With `locks` (conditions,
-- one from another by a comma) each of them that comes true winds it one step on, and it opens after the last. How far it has turned,
-- in tenths of a degree, is its `count`: what's let into it (`mark`) goes round with it
local function camera(me, home, seconds)
	local v = me.values
	if v.fx then
		world.watch(vector.create(v.fx, v.fy, v.fz), home, seconds)
	end
end
local function wind(me, from, to, n)
	for i = 1, n do
		local k = i / n
		me:hum("NA_SE_EV_ROCK_SLIDE")
		me:tilt(0, from + (to - from) * k * k * (3 - 2 * k))
		me:set("count", math.floor(10 * (from + (to - from) * k * k * (3 - 2 * k))))
		wait()
	end
end
-- which eyes are still open, as Navi would put it (`tells`: only the great lid does)
local WHERE = {
	{ "eye_one.on", "There's one in the first chamber, on\na tall column. It only looks at\nsomeone as high up as it is." },
	{ "eye_two.on", "There's one in the second chamber,\nby the broken ledge. It hides now\nand then, so wait for it." },
	{ "eye_three.on", "There's one at the bottom of the\ndrowned chamber. It won't come out\nwhile there's water over it." },
}
local function tell(me)
	local left, words = 0, ""
	for _, w in WHERE do
		if not world.is(w[1]) then
			left += 1
			words ..= "\n\n" .. w[2]
		end
	end
	if left == 0 then return end
	if world.is("plug.on") then
		words = string.gsub(words, "It won't come out\nwhile there's water over it.", "It came out when\nthe water went!")
	end
	me:say((left == 1 and "Only one eye left on the door!" or "One of the eyes on the door has shut!\nTwo are still open.") .. words)
end
function on_start(me)
	local v, home = me.values, me:home()
	local open = me:get("on") == 1
	local locks, turned = {}, 0
	for l in string.gmatch(v.locks or "", "[^,]+") do
		table.insert(locks, l)
	end
	local function done()
		local n = 0
		for _, l in locks do
			if world.is(l) then n += 1 end
		end
		return n
	end
	local known = done()
	if not open and known > 0 then
		turned = known * 40
		me:tilt(0, turned)
		me:set("count", turned * 10)
	end
	if not open then
		while #locks > 0 and known < #locks do
			wait(0.2)
			if done() > known then
				known += 1
				wait(0.4)
				world.sound("NA_SE_SY_CORRECT_CHIME")
				if known < #locks then
					camera(me, home, 2.6)
					wait(0.6)
					world.shake(2, 1)
					wind(me, turned, turned + 40, 22)
					turned += 40
					me:sound("NA_SE_EV_STONE_BOUND")
					if v.tells then
						wait(1.1)
						tell(me)
					end
				end
			end
		end
		if #locks == 0 then
			wait_until(function() return world.is(v.opens) end)
			wait(v.after or 0.5)
			world.sound("NA_SE_SY_CORRECT_CHIME")
		end
		camera(me, home, 4)
		wait(0.5)
		world.shake(3, 2.6)
		local k = 0
		while k < 1 do
			k = math.min(1, k + 0.018)
			-- it turns a little on the spot before it goes
			local s = math.max(0, (k - 0.22) / 0.78)
			me:hum("NA_SE_EV_ROCK_SLIDE")
			me:put(home - vector.create(0, v.down * s * s * (3 - 2 * s), 0))
			local round = turned + v.turns * k * k * (3 - 2 * k)
			me:tilt(0, round)
			if v.tells then me:set("count", math.floor(10 * round)) end
			wait()
		end
		me:sound("NA_SE_EV_STONE_BOUND")
	end
	me:put(home - vector.create(0, v.down, 0))
	me:set("on", true)
	me:show(false)
end
