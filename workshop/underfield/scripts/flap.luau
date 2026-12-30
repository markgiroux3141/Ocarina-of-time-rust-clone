-- a walkway on a hinge: it hangs down the wall until the wheel below hauls it up. `count`: how far down it still hangs, in tenths of a degree, for its rope and the drum
function on_start(me)
	local v = me.values
	local function at(a)
		me:tilt(a, 0)
		me:set("count", math.floor(a * 10 + 0.5))
	end
	if me:get("on") == 1 then
		at(0)
		return
	end
	at(v.hangs)
	wait_until(function() return world.is(v.rises) end)
	wait(0.5)
	local a, fast = v.hangs, 0
	while a > 0 do
		-- by jerks, as the paddles take the water
		fast = math.min(1.15, fast + 0.03)
		a = math.max(0, a - fast * (0.75 + 0.35 * math.sin(a * 0.45)))
		me:hum("NA_SE_EV_BRIDGE_OPEN")
		at(a)
		wait()
	end
	me:sound("NA_SE_EV_BRIDGE_OPEN_STOP")
	world.shake(3, 0.3)
	me:effect("dust", me:pos(), 1.2)
	for i = 1, 14 do
		at(1.6 * math.abs(math.sin(i * 0.8)) * math.exp(-i * 0.25))
		wait()
	end
	at(0)
	me:set("on", true)
end
