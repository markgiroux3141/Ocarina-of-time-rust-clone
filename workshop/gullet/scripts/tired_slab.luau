-- what the tired one holds. It comes down in jerks once Link is under it, and all the way once he's through
function on_start(me)
	local home, v = me:home(), me.values
	local function low(by, fast) me:go_to(home - vector.create(0, by, 0), fast) end
	local function past() return link:pos().z - home.z end
	while true do
		wait_until(function() return math.abs(past()) < 100 end)
		for i = 1, 5 do
			me:sound("NA_SE_EV_STONE_BOUND")
			world.shake(3, 0.4)
			low(v.sinks * i / 5, 110)
			if math.random() < 0.6 then me:sound("NA_SE_EN_MGANON_UNARI") end
			wait(0.5 + math.random() * 0.5)
		end
		wait_until(function() return math.abs(past()) > 185 end)
		if past() > 0 then
			-- he let go
			me:sound("NA_SE_EN_MGANON_DEAD1")
			low(v.low, 420)
			me:sound("NA_SE_EV_ROCK_BROKEN")
			world.shake(7, 0.8)
			for x = -150, 150, 60 do me:effect("dust", home - vector.create(x, v.low - 8, -160), 1.2) end
			wait_until(function() return past() > 700 or past() < -185 end)
		end
		low(0, 60)
	end
end
