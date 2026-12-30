-- a bridge on a hinge that a rope holds up: it falls once the rope is cut. Its `count` says how far up it still is, in tenths of a degree, for the rope that hangs on it
function on_start(me)
	local v = me.values
	local p = function(n) return vector.create(v[n .. "x"], v[n .. "y"], v[n .. "z"]) end
	if not world.is(v.falls) then
		me:tilt(-v.raised)
		me:set("count", v.raised * 10)
		wait_until(function() return world.is(v.falls) end)
		wait(0.35)
		world.watch(p("e"), p("l"), 3.6)
		wait(0.45)
		local a, fast, knocks = v.raised, 0, 0
		while knocks < 3 do
			fast += 0.34
			a -= fast
			if knocks == 0 then me:hum("NA_SE_EV_BRIDGE_OPEN") end
			if a <= 0 then
				a = 0
				knocks += 1
				if knocks == 1 then
					world.shake(5, 0.4)
					me:sound("NA_SE_EV_BRIDGE_OPEN_STOP")
					for i = -1, 1 do me:effect("dust", p("t") + vector.create(i * 34, 4, i * 20), 1.6) end
				end
				fast *= -0.28
			end
			me:tilt(-a)
			me:set("count", math.floor(a * 10))
			wait()
		end
		wait(0.5)
		world.sound("NA_SE_SY_CORRECT_CHIME")
	end
	me:tilt(0)
	me:set("count", 0)
end
