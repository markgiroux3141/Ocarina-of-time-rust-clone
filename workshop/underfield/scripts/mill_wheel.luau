-- turns with the brook: slowly while something drinks that, and then as it should
function on_start(me)
	local v = me.values
	local a = 0
	while true do
		local k = math.clamp(((world.get("spring.count") or 0) - 1000) / 1000, 0, 1)
		a = (a + (v.slow + (v.speed - v.slow) * k) / 20) % 360
		me:tilt(0, a)
		wait()
	end
end
