-- what lets go of the water. Something in the Whorl drinks it: once that's dead (`after`), the falls come down whole and strike the wheel under them, the wheel
-- hauls up the walkway, and the brook runs clear, each shown in its turn. `count`: to 1000 as the falls swell, on to 2000 as the brook clears; `on`: all of it is done
local v = me.values
local function p(n) return vector.create(v[n .. "x"], v[n .. "y"], v[n .. "z"]) end
local function count(from, to, n)
	for i = 1, n do
		local k = i / n
		me:set("count", math.floor(from + (to - from) * k * k * (3 - 2 * k)))
		wait()
	end
end
function on_start(me)
	if me:get("on") == 1 then
		me:set("count", 2000)
		return
	end
	me:set("count", 0)
	wait_until(function() return world.is(v.after) end)
	-- until Link has his feet on the ground: he may be coming down out of the blue light
	local still, y = 0, nil
	while still < 18 do
		local now = link:pos().y
		still = if y and math.abs(now - y) < 0.5 and now < 160 then still + 1 else 0
		y = now
		wait()
	end
	world.watch(p("a"), p("b"), 6)
	world.shake(2, 2.6)
	wait(1)
	count(0, 1000, 46)
	wait(2.4)
	world.watch(p("c"), p("d"), 11) -- until the next, however long the walkway takes
	wait(0.4)
	me:set("count", 1001)
	wait_until(function() return world.get("flap.on") == 1 end)
	wait(0.6)
	world.sound("NA_SE_SY_CORRECT_CHIME")
	wait(1)
	world.watch(p("e"), p("f"), 4.4)
	wait(0.7)
	count(1001, 2000, 44)
	me:set("on", true)
end
