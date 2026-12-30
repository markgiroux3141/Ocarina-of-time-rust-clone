-- what keeps a boulder where it is. Shot at, it tips over the edge and falls; it lies below ever after. x, y, z: how far below
function on_start(me)
	local v = me.values
	if me:get("on") ~= 1 then
		wait_until(function() return me:get("on") == 1 end)
		for i = 1, 6 do
			me:tilt(70 * (i / 6) ^ 2, 0)
			wait()
		end
		me:sound("NA_SE_EV_WOODPLATE_BOUND")
		local n = 14
		for i = 1, n do
			local t = i / n
			me:put(me:home() + vector.create(v.x * t, v.y * t * t, v.z * t))
			me:tilt(70 + 380 * t, 0)
			wait()
		end
		me:sound("NA_SE_EV_WOODPLATE_BOUND")
		me:effect("dust", me:home() + vector.create(v.x, v.y, v.z), 1)
	end
	me:tilt(90, 0)
	me:put(me:home() + vector.create(v.x, v.y, v.z))
end
function on_hit(me, by)
	if me:get("on") == 1 or by ~= "slingshot" and by ~= "arrow" then return end
	me:sound("NA_SE_EV_WOODBOX_BREAK")
	me:set("on", true)
end
