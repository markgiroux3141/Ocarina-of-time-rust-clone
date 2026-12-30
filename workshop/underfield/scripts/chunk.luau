-- a piece of it, that flies off and lies about ever after. x, y, z: where to, from where it was; high: how high it goes
function on_start(me)
	local v = me.values
	local to = vector.create(v.x, v.y, v.z)
	if not world.is(v.breaks) then
		me:show(false)
		wait_until(function() return world.is(v.breaks) end)
		me:show(true)
		local n = math.floor(v.time * 20)
		for i = 1, n do
			local t = i / n
			me:put(me:home() + to * t + vector.create(0, v.high * 4 * t * (1 - t), 0))
			me:tilt(v.turns * 360 * t, v.turns * 130 * t)
			wait()
		end
		me:effect("dust", me:pos(), 0.8)
	end
	me:show(true)
	me:put(me:home() + to)
	me:tilt(v.turns * 360, v.turns * 130)
end
