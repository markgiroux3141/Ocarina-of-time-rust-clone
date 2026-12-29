-- goes round and round: a windmill's sails, a water wheel. speed: degrees a second
function on_start(me)
	local a = 0
	while true do
		a = (a + (me.values.speed or 30) / 20) % 360
		me:tilt(0, a)
		wait()
	end
end
