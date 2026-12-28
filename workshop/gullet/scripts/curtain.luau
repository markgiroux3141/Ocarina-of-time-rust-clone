-- hair before the way out, until nothing holds it any more
function on_start(me)
	local home = me:home()
	wait_until(function()
		return world.get("knot_0.on") + world.get("knot_1.on") + world.get("knot_2.on") == 3
	end)
	wait(0.9)
	world.sound("NA_SE_SY_CORRECT_CHIME")
	for i = 1, 22 do
		me:put(home - vector.create(0, i * i * 0.5, 0))
		wait()
	end
	me:remove()
end
