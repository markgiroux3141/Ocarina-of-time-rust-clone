-- a great stone in a net that two ties hold up. With one cut it drops a little and swings on the other, and the game shows what that is; with both it falls,
-- and hauls the end of the bridge up as far as it goes down. Its `count` goes from 0 to 1000 with how far that is, for the bridge and the ropes; `on`: it's done
function on_start(me)
	local v = me.values
	local p = function(n) return vector.create(v[n .. "x"], v[n .. "y"], v[n .. "z"]) end
	local both = function() return world.is(v.one) and world.is(v.other) end
	local function at(s)
		me:set("count", math.floor(s * 1000 + 0.5))
		me:put(me:home() - vector.create(0, v.down * s, 0))
	end
	if both() then
		at(1)
		me:set("on", true)
		return
	end
	me:set("on", false)
	at(0)
	wait_until(function() return world.is(v.one) or world.is(v.other) end)
	local held = 0
	if not both() then
		local n = if world.is(v.one) then "h" else "k"
		wait(0.3)
		world.watch(p(n .. "e"), p(n .. "l"), 3.4)
		me:sound("NA_SE_EV_WOODPLATE_BOUND")
		local i = 0
		repeat -- it drops, and swings itself out on what's left
			i += 1
			local still = math.exp(-i * 0.05)
			held = 0.09 * (1 - math.cos(i * 0.5) * math.exp(-i * 0.16))
			at(held)
			me:tilt(7 * math.sin(i * 0.31) * still, 5 * math.sin(i * 0.27) * still)
			if i < 34 and i % 11 == 1 then me:sound("NA_SE_EV_WOODPLATE_BOUND") end
			wait()
		until both()
	end
	wait(0.3)
	world.watch(p("e"), p("l"), 7)
	wait(0.6)
	local s, fast, knocks = held, 0, 0
	while knocks < 3 do
		fast = math.min(0.020, fast + 0.0006) -- a whole bridge hangs on the other end: it goes down steadily
		s += fast
		if knocks == 0 then me:hum("NA_SE_EV_BRIDGE_OPEN") end
		if s >= 1 then
			s = 1
			knocks += 1
			if knocks == 1 then
				me:sound("NA_SE_EV_BRIDGE_OPEN_STOP")
				world.shake(4, 0.4)
				me:effect("dust", p("d"), 1.4)
			end
			fast *= -0.22
		end
		at(s)
		me:tilt(4 * math.sin(s * 9), 3 * math.sin(s * 7 + 1))
		wait()
	end
	at(1)
	me:tilt(0, 0)
	me:set("on", true)
	wait(0.7)
	world.sound("NA_SE_SY_CORRECT_CHIME")
end
