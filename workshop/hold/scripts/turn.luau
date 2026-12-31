-- A gear on a wall: turns in its own plane. speed: degrees a second; ahead: how far round it begins, so that its teeth meet the next one's
function on_start(me)
	local a = me.values.ahead or 0
	while true do
		a = (a + me.values.speed / 20) % 360
		me:tilt(0, a)
		wait()
	end
end
