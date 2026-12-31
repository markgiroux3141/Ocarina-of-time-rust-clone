-- One of the statues beside the road. Only this one isn't: he stands as stone does until Link is right beside him; then the snow comes off,
-- and he looks after him for as long as he can be seen. `wakes`, `minds`: how near, and how far he still turns
local v = me.values
local said, talking, awake = 0, false, false

function on_start(me)
	local home = me:facing()
	me:play("idle", 0)
	while true do
		wait_until(function() return me:near_link(v.wakes) end)
		if not awake then
			awake = true
			me:sound("NA_SE_EV_STONE_STATUE_OPEN")
			for i = 1, 16 do
				me:tilt(0, 2.2 * math.sin(i * 2.4) * (1 - i / 16))
				if i % 4 == 1 then me:effect("dust", me:pos() + vector.create(math.random(-40, 40), v.high * (0.4 + 0.15 * i / 4), math.random(-40, 40)), 0.6) end
				wait()
			end
			me:tilt(0, 0)
			me:sound(v.voice)
			me:play("idle", 0.7)
		end
		while me:near_link(v.minds) do
			if not talking then me:step_to(link:pos(), 0, 40) end
			wait()
		end
		-- nobody there: he's a statue again
		me:turn_to(home, 40)
		me:play("idle", 0)
		awake = false
	end
end

function on_talk(me)
	if not awake then return end
	talking = true
	me:play("talk", 0.8)
	said = math.min(said + 1, #v.says)
	me:say(v.says[said])
	me:play("idle", 0.7)
	talking = false
end

function on_hit(me)
	me:sound(awake and v.voice or "NA_SE_IT_SHIELD_BOUND")
end
