-- every other one of the weaver's arms. They stay on the ceiling when she comes down
function on_start(me)
	local v = me.values
	local last, gone = nil, 0
	while true do
		local p = world.where("weaver")
		if p then
			p = vector.create(p.x, v.up, p.z)
			if last then gone += vector.magnitude(p - last) end
			last = p
			local s = math.sin(gone / 26) * v.way
			me:put(p + vector.create(0, -math.max(math.cos(gone / 26) * v.way, 0) * 9, 0))
			me:face(s * 11)
		end
		wait()
	end
end
