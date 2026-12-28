-- somebody under a blanket. They hold their breath when Link comes close
function on_start(me)
	local t, held = 0, false
	while true do
		local d = me:link_distance()
		if d > 600 then
			wait(0.5)
		elseif d < 78 then
			if not held then
				held = true
				wait(1.2)
				me:sound("NA_SE_EN_PO_LAUGH")
			end
			wait(0.2)
		else
			held = false
			t += 0.075
			me:scale(vector.create(1, 1 + 0.10 * math.sin(t), 1 + 0.012 * math.sin(t)))
			if math.sin(t) > 0.995 then me:sound("NA_SE_EN_MIMICK_BREATH") end
			wait()
		end
	end
end
