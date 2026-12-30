-- an eye let into the great lid: it goes where the lid goes, and shuts when its twin on a column does (`eye`). `round`: how far round
-- the lid from the top, `out`: how far from its middle, `before`: how far before it. The open one (`open`) lies over the shut one
function on_start(me)
	local v = me.values
	if me:get("on") == 1 or world.get("lid.on") == 1 then me:show(false) return end
	local f = math.rad(me:facing())
	local ahead, right = vector.create(math.sin(f), 0, -math.cos(f)), vector.create(math.cos(f), 0, math.sin(f))
	local late = 0
	while world.get("lid.on") ~= 1 do
		local turned = world.get("lid.count") / 10
		local a = math.rad(v.round + turned)
		local lid = world.where("lid")
		if lid then
			me:put(lid + ahead * v.before + vector.create(0, math.cos(a) * v.out, 0) + right * (math.sin(a) * v.out))
			me:tilt(0, turned)
		end
		if v.open and world.is(v.eye) then
			late += 1
			-- after the picture has gone over to the door
			if late > 24 then
				if late == 25 then me:sound("NA_SE_EN_OCTAROCK_SINK") end
				local k = 1 - (late - 24) / 8
				if k <= 0 then break end
				me:scale(vector.create(1, k, 1))
			end
		end
		wait()
	end
	me:set("on", true)
	me:show(false)
end
