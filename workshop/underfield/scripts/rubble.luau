-- a heap of rock in the mouth of a cave, until something heavier falls on it (its pieces: chunk.luau)
function on_start(me)
	local v = me.values
	if not world.is(v.breaks) then
		wait_until(function() return world.is(v.breaks) end)
		for _, d in { -60, 0, 60 } do me:effect("dust", me:pos() + vector.create(d, 60, d * 0.5), 3) end
	end
	me:remove()
end
