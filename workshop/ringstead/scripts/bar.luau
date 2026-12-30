-- the bar across the door to the church. On this side of it, which is odd. `on`: it's off, and stands beside the door
function on_start(me)
	local home = me:home()
	local aside = home + vector.create(6, -8, -50)
	if me:get("on") == 1 then
		me:put(aside)
		me:tilt(0, -82)
		return
	end
	me:button("open")
	wait_until(function() return me:get("on") == 1 end)
	me:sound("NA_SE_EV_WOODPLATE_BOUND")
	for i = 1, 12 do
		me:put(home + vector.create(8 * i / 12, 14 * i / 12, 0))
		wait()
	end
	local from = me:pos()
	for i = 1, 14 do
		local k = i / 14
		me:put(from + (aside - from) * k * k)
		me:tilt(0, -82 * k)
		wait()
	end
	me:sound("NA_SE_EV_WOOD_BOUND")
end
function on_talk(me)
	if me:get("on") ~= 1 then me:set("on", true) end
end
