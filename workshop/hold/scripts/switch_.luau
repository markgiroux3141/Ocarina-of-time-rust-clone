-- Struck, it's on, and stays so
function on_start(me)
	me:tilt(0, me:get("on") == 1 and -26 or 26)
end

function on_hit(me)
	if me:get("on") == 1 then return end
	me:sound("NA_SE_EV_STONE_BOUND")
	me:set("on", true)
	for i = 1, 6 do
		me:tilt(0, 26 - 52 * i / 6)
		wait()
	end
end
