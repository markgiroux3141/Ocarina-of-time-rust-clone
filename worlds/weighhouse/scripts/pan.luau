-- One pan of the great scales. What lies on the two sides decides where it hangs. The old weight (2) has always
-- lain in the west; weight_b (2) lies in the east once its rope is burnt; Link weighs 1 while he wears the Iron
-- Boots. `count` is -1 at the bottom, 0 level, 1 at the top, and 5 on the way.
-- values: side (1 the west pan, -1 the east one)

local STEP, SPEED = 360, 110

-- Which pan Link stands on: 1 west, -1 east, 0 neither.
local function stands()
	local p = link:pos()
	if p.z < -630 or p.z > -340 or math.abs(p.x) < 210 or math.abs(p.x) > 490 then
		return 0
	end
	local side = -math.sign(p.x)
	-- on the floor of a shaft, under a pan that hangs higher up, he weighs nothing on it
	local pan = world.where(if side == 1 then "pan_w" else "pan_e")
	return if pan and p.y > pan.y - 30 then side else 0
end

local function belongs(side)
	local west = 2
	if world.is("weight_b.on") then
		west -= 2
	end
	if world.is("wears iron_boots") then
		west += stands()
	end
	return -math.sign(west) * side
end

function on_start(me)
	local home, side = me:home(), me.values.side
	local function at(count)
		return home + vector.create(0, count * STEP, 0)
	end
	local now = belongs(side)
	me:put(at(now))
	me:set("count", now)
	while true do
		local there = belongs(side)
		if there ~= now then
			me:set("count", 5)
			me:sound("NA_SE_EV_CHAIN_KEY_UNLOCK")
			me:go_to(at(there), SPEED)
			me:sound("NA_SE_EV_STONE_BOUND")
			me:set("count", there)
			now = there
		end
		wait()
	end
end
