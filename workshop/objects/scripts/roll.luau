-- goes round about its own length, away from whoever looks at it: a spit, a mill's shaft. speed: degrees a second
function on_start(me)
	local a = 0
	while true do
		a = (a + (me.values.speed or 30) / 20) % 360
		me:tilt(a, 0)
		wait()
	end
end
