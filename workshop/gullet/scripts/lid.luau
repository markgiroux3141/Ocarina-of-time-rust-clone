-- one of the eye's two lids: folded away until it blinks. Both blink together, by the world's shared count
function on_start(me)
	local side = me.values.side
	local open = 74
	me:tilt(-side * open, 0)
	while true do
		wait_until(function() return link:pos().z > 1330 end)
		if side < 0 then
			wait(3 + math.random() * 4)
			world.set("blink", world.get("blink") + 1)
		else
			local was = world.get("blink")
			wait_until(function() return world.get("blink") ~= was end)
		end
		for _, a in { 50, 24, 0, 0, 0, 20, 44, 62, 74 } do
			me:tilt(-side * a, 0)
			wait()
		end
		if side < 0 then me:sound("NA_SE_EN_DEADHAND_BITE") end
	end
end
