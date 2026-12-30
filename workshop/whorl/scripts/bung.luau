-- a lid at the bottom of the water: it goes to pieces when something heavy lands on it. `lean`: how it leans; `bubbles`: the height of
-- the water that air comes up through round its edge until then
function on_start(me)
	local v, home = me.values, me:home()
	local lean = v.lean or 0
	me:tilt(lean, 0)
	if not world.is(v.opens) then
		local t = 0
		while not world.is(v.opens) do
			t += 1
			if v.bubbles and t % 14 == 0 and me:near_link(900) then
				me:effect("splash", vector.create(home.x + math.random(-34, 34), v.bubbles, home.z + math.random(-34, 34)), 0.35)
				if t % 42 == 0 then me:sound("NA_SE_EN_OCTAROCK_BUBLE") end
			end
			wait()
		end
		wait(v.after or 0.05)
		me:sound("NA_SE_EV_WALL_BROKEN")
		for i = 1, 14 do
			if v.bubbles then
				me:effect("splash", vector.create(home.x + math.random(-70, 70), v.bubbles, home.z + math.random(-70, 70)), 1.6)
				me:effect("dust", home, 1.6)
			end
			me:tilt(lean - i * i * 0.6, i * 3)
			me:put(home - vector.create(0, i * i * 0.9, 0))
			wait()
		end
	end
	me:put(home - vector.create(0, v.down, 0))
	me:set("on", true)
	me:show(false)
end
