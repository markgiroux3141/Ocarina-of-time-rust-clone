-- the wheel under the falls: it stands until the whole of them reaches its paddles, and never stops again. The drum on its axle (`winds`) only turns while the walkway goes up
function on_start(me)
	local v = me.values
	local a, fast = 0, 0
	while true do
		if v.winds then
			local left = world.get("flap.count") or 0
			a = left / 10 * 9
		else
			local k = math.clamp(((world.get("spring.count") or 0) - 450) / 550, 0, 1)
			fast += (k * v.speed - fast) * 0.05
			a = (a - fast / 20) % 360
			if fast > 3 and world.get("spring.on") ~= 1 and math.random() < 0.3 then me:effect("splash", me:home() + vector.create(math.random(-18, 18), 20, -60), 0.7) end
		end
		me:tilt(0, a)
		wait()
	end
end
