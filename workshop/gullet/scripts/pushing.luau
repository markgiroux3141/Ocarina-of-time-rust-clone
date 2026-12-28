-- something behind the wallpaper, as Link comes by
function on_start(me)
	local out, t, was = 0, math.random() * 6, false
	me:show(false)
	while true do
		local d = me:link_distance()
		if d > 600 then
			wait(0.4)
		else
			local near = d < 78
			if near and not was then me:sound("NA_SE_EN_DEADHAND_GRIP") end
			was = near
			out += ((near and 1 or 0) - out) * (near and 0.20 or 0.06)
			t += 0.3
			me:show(out > 0.04)
			me:scale(vector.create(math.max(0.02, out * (1 + 0.10 * math.sin(t))), 1, 1))
			wait()
		end
	end
end
