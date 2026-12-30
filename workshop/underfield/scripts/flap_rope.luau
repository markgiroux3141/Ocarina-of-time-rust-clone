-- the rope from the crane to the end of the walkway, wherever that is. Its model hangs down, `drawn` long. h: the hinge; d: which way the walkway goes; t: to its right
function on_start(me)
	local v = me.values
	local h, d, t = vector.create(v.hx, v.hy, v.hz), vector.create(v.dx, 0, v.dz), vector.create(v.tx, 0, v.tz)
	local up = vector.create(0, 1, 0)
	while true do
		local a = math.rad((world.get("flap.count") or 0) / 10)
		local on = d * math.cos(a) - up * math.sin(a)
		local to = h + on * v.long + t * 40 + (up * math.cos(a) + d * math.sin(a)) * 12 - me:home()
		local flat = math.sqrt(to.x * to.x + to.z * to.z)
		me:scale(vector.create(1, vector.magnitude(to) / v.drawn, 1))
		me:face(me:home() - vector.create(to.x, 0, to.z))
		me:tilt(math.deg(math.atan2(flat, -to.y)), 0)
		wait()
	end
end
