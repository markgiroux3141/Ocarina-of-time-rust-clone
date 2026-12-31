-- The short cut: it waits at the top until somebody has stepped on it there. From then on it takes whoever steps on it to its other end,
-- and comes to the end he's at. `needs`: a condition before which it doesn't run at all
local v = me.values

local function goes(y)
	local p = me:home()
	p = vector.create(p.x, y, p.z)
	while me:step_to(p, v.pace, 0) > 1 do
		me:hum("NA_SE_EV_BRIDGE_OPEN")
		wait()
	end
	me:put(p)
	me:sound("NA_SE_EV_STONE_BOUND")
end

function on_start(me)
	if v.needs then wait_until(function() return world.is(v.needs) end) end
	local at = v.high
	while true do
		if me:link_on() then
			wait(0.7)
			if me:link_on() then
				me:set("on", 1)
				at = at == v.high and v.low or v.high
				goes(at)
				wait_until(function() return not me:link_on() end)
			end
		elseif me:get("on") == 1 then
			local p, l = me:pos(), link:pos()
			local flat = vector.magnitude(vector.create(p.x - l.x, 0, p.z - l.z))
			local other = at == v.high and v.low or v.high
			if flat < 320 and math.abs(l.y - other) < 60 then
				at = other
				goes(at)
			end
		end
		wait(0.1)
	end
end
