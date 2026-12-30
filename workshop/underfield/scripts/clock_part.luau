-- What moves in the clock. is: "key", "pendulum", "minute" or "hour"; n: which part it is as it's put in; runs: the clock goes
local v = me.values
local function stage() return v.runs and 0 or world.get("clock.count") end

function on_start(me)
	local home, a = me:home(), 0
	if v.n and stage() == v.n then -- Link puts it in
		for i = 1, 24 do
			local k = 1 - i / 24
			me:put(home + vector.create(0, (v.is == "key" and 0 or 14) * k, 52 * k * k + 6 * k))
			wait()
		end
		me:put(home)
		me:sound("NA_SE_EV_CHAIN_KEY_UNLOCK")
	end
	if v.is == "key" then
		while stage() < 10 do
			wait(0.1)
		end
		for turn = 1, 4 do
			for i = 1, 9 do
				me:hum("NA_SE_EV_WOOD_GEAR") -- (with me:sound it would never end)
				a = a + 20
				me:tilt(0, a)
				wait()
			end
			wait(0.12)
		end
	elseif v.is == "pendulum" then
		local t, far = 0, 0
		if v.runs then
			far = 7
		end
		while true do
			if v.runs or stage() >= 11 then
				far = math.min(far + 0.14, 7)
				local was = math.sin(t)
				t = t + 0.05 * math.pi
				if was * math.sin(t) < 0 and me:link_distance() < 420 then
					me:sound("NA_SE_IT_WOODSTICK_BROKEN")
				end
			end
			me:tilt(0, far * math.sin(t))
			wait()
		end
	else
		local rate = v.is == "minute" and 0.1 or 0.1 / 12 -- degrees a second: a clock's
		a = v.runs and 0 or v.at
		me:tilt(0, a)
		while not v.runs and stage() < 12 do
			wait(0.1)
		end
		while not v.runs and math.abs(a) > 0.05 do
			a = a * 0.9
			me:tilt(0, a)
			wait()
		end
		while v.runs do
			a = (a + rate * 0.25) % 360
			me:tilt(0, a)
			wait(0.25)
		end
	end
end
