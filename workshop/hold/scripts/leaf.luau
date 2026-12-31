-- Half of one of the Tor's doors. `side`: which half; `with`: the way in that it belongs to (doorway.luau), whose `on` it follows.
-- Whoever has just come through finds it open, and it shuts behind him
local v = me.values
local WIDE = 108

local function swing(me, home, from, to, long)
	for i = 1, long do
		local t = i / long
		me:face(home - v.side * WIDE * (from + (to - from) * t * t * (3 - 2 * t)))
		wait()
	end
end

function on_start(me)
	local home = me:facing()
	if v.shuts and me:near_link(v.shuts) then
		me:face(home - v.side * WIDE)
		wait(0.9)
		swing(me, home, 1, 0, 18)
		if v.side > 0 then
			me:sound("NA_SE_EV_STONE_BOUND")
			world.shake(2, 0.2)
		end
	end
	wait_until(function() return world.get(v.with .. ".on") == 1 end)
	swing(me, home, 0, 1, 20)
end
