-- Struck, it counts one on, and leans the other way
local busy = false

function on_start(me)
	me:tilt(0, 22)
end

function on_hit(me)
	if busy then return end
	busy = true
	me:sound("NA_SE_EV_STONE_BOUND")
	me:set("count", (me:get("count") + 1) % 3)
	for i = 1, 8 do
		me:tilt(0, 22 * math.cos(math.pi * i / 4))
		wait()
	end
	wait(0.5)
	busy = false
end
