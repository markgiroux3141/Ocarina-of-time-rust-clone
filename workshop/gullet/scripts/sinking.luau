-- somebody holds it, and can't hold Link as well
function on_start(me)
	local home, v = me:home(), me.values
	local y = 0
	while true do
		if me:link_on() then
			if y == 0 then me:sound("NA_SE_EN_MGANON_UNARI") end
			y = math.min(y + v.fast * 0.05, v.down)
		else
			y = math.max(y - 70 * 0.05, 0)
		end
		me:put(home - vector.create(math.sin(y * 0.9) * math.min(y, 1.5), y, 0))
		wait()
	end
end
