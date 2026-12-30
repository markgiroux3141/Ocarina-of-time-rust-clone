-- a rope that's pulled straight, from where it stands to something that moves. Its model hangs down, 100 long. x, y, z: where the other end is at first;
-- dx, dy, dz: how much further that is once `by` has counted to 1000; cut: when it's gone
function on_start(me)
	local v = me.values
	local a, b, on = me:home(), vector.create(v.x, v.y, v.z), vector.create(v.dx, v.dy, v.dz)
	while not (v.cut and world.is(v.cut)) do
		local d = b + on * ((world.get(v.by .. ".count") or 0) / 1000) - a
		local flat = math.sqrt(d.x * d.x + d.z * d.z)
		me:scale(vector.create(1, vector.magnitude(d) / 100, 1))
		if flat > 0.5 then me:face(a - vector.create(d.x, 0, d.z)) end
		me:tilt(math.deg(math.atan2(flat, -d.y)), 0)
		wait()
	end
	me:remove()
end
