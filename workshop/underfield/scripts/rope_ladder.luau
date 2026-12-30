-- as long as its roll has come down. roll: which
function on_start(me)
	local v = me.values
	if not world.is(v.roll .. ".on") then
		me:show(false)
		me:scale(vector.create(1, 0.02, 1))
		wait_until(function() return world.is(v.roll .. ".on") and (world.get(v.roll .. ".count") or 0) > 0 end)
		me:show(true)
		local s = 0.02
		while s < 1 do
			s = math.max(0.02, math.min(1, world.get(v.roll .. ".count") / 1000))
			me:scale(vector.create(1, s, 1))
			wait()
		end
	end
	me:show(true)
	me:scale(vector.create(1, 1, 1))
end
