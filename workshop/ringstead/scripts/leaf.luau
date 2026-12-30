-- The leaf of the drawbridge. It stands on end until the gate's guard says so, and then it's let down, slowly, on its chains.
-- `count` is how far up it still is, in tenths of a degree: the chains go by it. `on`: it's down, and stays so
function on_start(me)
	local v = me.values
	local p = function(n) return vector.create(v[n .. "x"], v[n .. "y"], v[n .. "z"]) end
	if me:get("on") ~= 1 then
		me:tilt(-v.raised)
		me:set("count", v.raised * 10)
		wait_until(function() return world.is(v.falls) end)
		wait(0.3)
		world.watch(p("e"), p("l"), 7.2)
		wait(0.6)
		me:sound("NA_SE_EV_BRIDGE_OPEN_STOP")
		wait(0.5)
		local a, speed = v.raised, 0
		while a > 0 do
			-- it goes in jerks, a tooth of the wheel at a time
			speed = math.min(speed + 0.05, 0.95)
			a = math.max(0, a - speed * (0.8 + 0.35 * math.sin(a * 0.9)))
			me:hum("NA_SE_EV_BRIDGE_OPEN")
			me:tilt(-a)
			me:set("count", math.floor(a * 10))
			wait()
		end
		world.shake(4, 0.4)
		me:sound("NA_SE_EV_BRIDGE_OPEN_STOP")
		for i = -1, 1 do me:effect("dust", p("t") + vector.create(i * 40, 4, 0), 1.7) end
		me:set("on", true)
		wait(1)
	end
	me:tilt(0)
	me:set("count", 0)
end
