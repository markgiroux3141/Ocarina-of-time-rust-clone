-- Two links of a chain that holds the drawbridge: `i` is how many are between it and the leaf. As the leaf comes up they go in at the slot over the gate
function on_start(me)
	local v = me.values
	local slot = vector.create(v.x, v.sy, v.sz)
	local was = -1
	while true do
		local a = world.get(v.leaf .. ".count") / 10
		if a ~= was then
			was = a
			local r = math.rad(a)
			local ring = vector.create(v.x, v.hy + math.sin(r) * v.l + math.cos(r) * 4, v.hz + math.cos(r) * v.l - math.sin(r) * 4)
			local d = slot - ring
			local far = vector.magnitude(d)
			local along = v.k * (v.i + 0.5)
			me:show(along < far + 5)
			me:put(ring + d * (along / far))
			me:face(0)
			me:tilt(-math.deg(math.atan2(d.y, -d.z)))
		end
		wait()
	end
end
