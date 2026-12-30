-- a rope ladder rolled up over an edge, tied with red rags. Untied, it goes down turning and leaves the ladder behind it (rope_ladder.luau), and the game shows it.
-- Its `count` goes from 0 to 1000. by: what unties it; long: how far down; x, z: how far out over the edge first; back: how much higher it lies than the ladder begins
function on_start(me)
	local v = me.values
	local p = function(n) return vector.create(v[n .. "x"], v[n .. "y"], v[n .. "z"]) end
	if me:get("on") == 1 then
		me:set("count", 1000)
		me:remove()
		return
	end
	me:set("count", 0)
	wait_until(function() return me:get("on") == 1 end)
	world.watch(p("e"), p("l"), 3.4)
	wait(0.4)
	local from = me:home()
	local over = from + vector.create(v.x, 0, v.z)
	if v.x ~= 0 or v.z ~= 0 then
		for i = 1, 8 do
			me:put(from + (over - from) * (i / 8) + vector.create(0, 6 * math.sin(i / 8 * 3.14), 0))
			me:tilt(-i * 22, 0)
			wait()
		end
	end
	local s, fast, knock = 0, 0, 0
	while s < 1 do
		fast = math.min(0.045, fast + 0.0022)
		s = math.min(1, s + fast)
		me:set("count", math.floor(s * 1000))
		me:put(over - vector.create(0, (v.long + v.back - 12) * s, 0))
		me:tilt(-176 - s * v.long * 2.4, 0)
		me:scale(1 - 0.6 * s)
		if math.floor(s * 12) ~= knock then
			knock = math.floor(s * 12)
			me:sound("NA_SE_PL_LAND_LADDER")
		end
		wait()
	end
	me:sound("NA_SE_EV_WOODPLATE_BOUND")
	me:effect("dust", me:pos(), 1.2)
	wait(0.7)
	world.sound("NA_SE_SY_CORRECT_CHIME")
	me:remove()
end
function on_hit(me, by)
	if me:get("on") == 1 then return end
	local close = by == "sword" or by == "stick" or by == "boomerang"
	if me.values.by == "sword" and not close or me.values.by == "shot" and by ~= "slingshot" and by ~= "arrow" then return end
	me:sound("NA_SE_IT_SWORD_STRIKE")
	me:effect("dust", me:pos(), 0.5)
	me:set("on", true)
end
