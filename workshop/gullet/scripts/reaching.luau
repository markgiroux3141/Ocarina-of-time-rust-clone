-- an arm through the bars, for as long as there's somebody to reach for
function on_start(me)
	local home, out, t = me:home(), 0, math.random() * 6
	me:tilt(90, 0)
	while true do
		local near = me:link_distance() < 170
		out += ((near and 1 or 0) - out) * 0.16
		t += 0.35
		me:show(out > 0.03)
		me:put(home + vector.create(-me.values.side * -1 * (1 - out) * 62, math.sin(t) * 1.5 * out, 0))
		me:tilt(90 + math.sin(t * 0.8) * 9, math.sin(t) * 8)
		if near and math.random() < 0.02 then me:sound("NA_SE_EN_DEADHAND_HAND_AT") end
		wait(me:link_distance() < 500 and 0.05 or 0.5)
	end
end
