-- what's left of something once it's cut: it drops, and stays where it lands. after: the condition; down: how far; x, z: how far aside; tips: how far over it ends up
local function lie(me, t)
	local v = me.values
	me:put(me:home() + vector.create((v.x or 0) * t, -v.down * t * t, (v.z or 0) * t))
	me:tilt((v.tips or 0) * t, 0)
end
function on_start(me)
	local v = me.values
	if not world.is(v.after) then
		me:show(false)
		wait_until(function() return world.is(v.after) end)
		me:show(true)
		local n = math.max(5, math.floor(math.sqrt(v.down) * 1.7))
		for i = 1, n do
			lie(me, i / n)
			wait()
		end
		me:sound("NA_SE_EV_WOODPLATE_BOUND")
		me:effect("dust", me:pos(), 0.4)
	end
	me:show(true)
	lie(me, 1)
end
