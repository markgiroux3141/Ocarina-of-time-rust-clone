-- The gate to the crypt. A weight on the other end of its chain is heavier than it is, so left alone it's up. Two of the dead hang on
-- to it (`holder_1`, `holder_2`) for as long as something keeps them on their feet. `count`: how far up it is
function on_start(me)
	local v, home = me.values, me:home()
	local function held() return world.is("not hush.on and (holder_1.on or holder_2.on)") end
	local h, speed, was = held() and 0 or v.up, 0, 0
	while true do
		local to = held() and 0 or v.up
		local p = link:pos()
		local under = math.abs(p.x - home.x) < 52 and math.abs(p.z - home.z) < 26
		if h < to then
			speed = math.min(speed + 0.35, 4)
			h = math.min(to, h + speed)
			if h == to then me:sound("NA_SE_EV_BRIDGE_OPEN_STOP") else me:hum("NA_SE_EV_BRIDGE_OPEN") end
		elseif h > to and not under then
			speed = math.min(speed + 0.3, 5)
			h = math.max(to, h - speed)
			if h == to then
				me:sound("NA_SE_EV_IRON_DOOR_CLOSE")
				world.shake(1, 0.2)
			else
				me:hum("NA_SE_EV_BRIDGE_OPEN")
			end
		else
			speed = 0
		end
		me:put(home + vector.create(0, h, 0))
		if h ~= was then me:set("count", math.floor(h + 0.5)) end
		was = h
		wait()
	end
end
