-- a fire that's never quite still
function on_start(me)
	local t = math.random() * 10
	while true do
		t += 1 / 20
		local k = 0.5 + 0.28 * math.sin(t * 7.3) + 0.22 * math.sin(t * 12.7 + 1)
		me:scale(vector.create(1.06 - 0.10 * k, 0.90 + 0.22 * k, 1.06 - 0.10 * k))
		me:tilt(2.5 * math.sin(t * 5.1), 2.5 * math.sin(t * 6.3 + 2))
		wait()
	end
end
