-- A gate or a door on its hinge: opens when `opens` holds, by `far` degrees; if it held already as Link came in, it stands open
local v = me.values

function on_start(me)
	local a = me:facing()
	if world.is(v.opens) then
		me:face(a + v.far)
		return
	end
	wait_until(function() return world.is(v.opens) end)
	me:sound(v.sound)
	for i = 1, 30 do
		local k = i / 30
		me:face(a + v.far * k * k * (3 - 2 * k))
		wait()
	end
end
