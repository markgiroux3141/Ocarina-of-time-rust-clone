-- a blade that falls when a handle's pulled, and is wound up again. by: the handle; drop: how far
function on_start(me)
	local p = me:pos()
	local drop = me.values.drop or 60
	while true do
		wait_until(function() return world.get(me.values.by .. ".on") == 1 end)
		local v, y = 0, 0
		while y < drop do
			v = v + 5
			y = math.min(drop, y + v)
			me:put(p - vector.create(0, y, 0))
			wait()
		end
		me:sound("NA_SE_IT_SHIELD_BOUND")
		wait(1.5)
		for i = 1, 40 do
			me:put(p - vector.create(0, drop * (1 - i / 40), 0))
			wait()
		end
		wait_until(function() return world.get(me.values.by .. ".on") ~= 1 end)
	end
end
