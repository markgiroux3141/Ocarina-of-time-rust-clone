-- goes round, upright: a globe, a weathervane. speed: degrees a second; gusts: it hesitates and turns back, as wind does
function on_start(me)
	local a, t = me:facing(), 0
	while true do
		t = t + 0.05
		if me.values.gusts then me:face(a + 50 * math.sin(t * 0.5) + 24 * math.sin(t * 1.7) + 7 * math.sin(t * 5.1))
		else a = (a + (me.values.speed or 30) / 20) % 360; me:face(a) end
		wait()
	end
end
