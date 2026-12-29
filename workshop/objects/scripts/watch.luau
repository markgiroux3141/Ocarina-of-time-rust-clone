-- it looks at Link, but it only turns while nobody's looking at it. near: how close he must be; most: how far round it can turn
function on_start(me)
	local home = me:facing()
	while true do
		wait_until(function() return me:near_link(me.values.near or 400) and not me:seen() end)
		me:face(link:pos())
		local d = (me:facing() - home + 540) % 360 - 180
		local most = me.values.most or 75
		if d > most or d < -most then me:face(home + (d > 0 and most or -most)) end
		wait(0.3)
	end
end
