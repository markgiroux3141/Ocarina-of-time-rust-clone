-- The pan of the toll scale. The block weighs it down, and that opens the way in. `on`: it's paid.

local DEEP = 22

function on_start(me)
	local down = me:home() - vector.create(0, DEEP, 0)
	if world.is("toll.on") then
		me:put(down)
		return
	end
	wait_until(function()
		local block = world.where("block")
		if not block then
			return false
		end
		local away = block - me:home()
		return math.abs(away.x) < 1 and math.abs(away.z) < 1
	end)
	me:go_to(down, 60) -- at once: once it's down the block can't be pushed on
	me:sound("NA_SE_EV_FOOT_SWITCH")
	wait(0.4)
	-- the bars go up while the picture is on the door
	world.watch(vector.create(110, 95, 190), vector.create(0, 45, 40), 2.2)
	wait(0.5)
	me:set("on", true)
	wait(0.8)
	world.sound("NA_SE_SY_CORRECT_CHIME")
end
