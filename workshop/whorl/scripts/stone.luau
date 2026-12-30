-- the snail that fell: it isn't there until `falls` holds, and then it's a step
function on_start(me)
	local home = me:home()
	if not world.is(me.values.falls) then
		me:show(false)
		me:put(home - vector.create(0, 3000, 0))
		wait_until(function() return world.is(me.values.falls) end)
	end
	me:put(home)
	me:show(true)
	for i = 1, 14 do -- it settles
		me:put(home - vector.create(0, 7 * math.abs(math.cos(i * 0.7)) * math.exp(-i * 0.28), 0))
		wait()
	end
	me:put(home)
end
