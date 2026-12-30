-- what hangs in the shaft: as high as the wheel (`by`) has wound it, and never quite still
function on_start(me)
	local v = me.values
	local home, t = me:home(), 0
	while true do
		t += 1 / 20
		me:put(vector.create(home.x, (world.get(v.by .. ".count") or home.y * 10) / 10, home.z))
		me:tilt(1.3 * math.sin(t * 1.15), 1.0 * math.sin(t * 0.93 + 1))
		wait()
	end
end
