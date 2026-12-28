-- The weight over the east pan. It hangs there until its rope is burnt; then it falls, as soon as Link is in the hall
-- to see it. From then on it lies on the pan and goes where the pan goes. `on`: it lies there.

local PLACE = vector.create(60, 0, -75) -- where on the pan

local function on_pan()
	return world.where("pan_e") + PLACE
end

local function in_hall()
	local p = link:pos()
	return math.abs(p.x) < 440 and p.z < -10 and p.z > -890
end

function on_start(me)
	if not world.is("weight_b.on") then
		wait_until(function() return world.is("rope.on") and in_hall() end)
		world.watch(vector.create(-430, 560, -60), vector.create(170, 330, -485), 7)
		wait(1)
		local there, speed = me:home(), 0
		while there.y > on_pan().y do
			speed += 3
			there -= vector.create(0, speed, 0)
			me:put(vector.create(there.x, math.max(there.y, on_pan().y), there.z))
			wait()
		end
		me:sound("NA_SE_EV_STONE_BOUND")
		world.sound("NA_SE_EV_METAL_BOX_BOUND")
		world.shake(6, 0.6)
		for _, off in { vector.create(-50, 0, 0), vector.create(50, 0, 0), vector.create(0, 0, 50), vector.create(0, 0, -50) } do
			me:effect("dust", on_pan() + off, 1.5)
		end
		me:set("on", true)
	end
	while true do
		me:put(on_pan())
		wait()
	end
end
