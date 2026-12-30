-- the other end of the gate's chain: as far down as the gate is up
function on_start(me)
	local home = me:home()
	while true do
		me:put(home - vector.create(0, world.get("gate.count") * 0.9, 0))
		wait()
	end
end
