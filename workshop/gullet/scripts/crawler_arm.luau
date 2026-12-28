-- one of its two arms: out in front, down, and it pulls
function on_start(me)
	local v = me.values
	me:show(false)
	local t = 0
	while true do
		local n = world.get("crawler.count")
		local p = world.where("crawler")
		if n == 0 or not p then
			wait(0.1)
		else
			me:show(true)
			local a = n == 1 and p.z / 34 * v.way or 0
			if n == 2 then
				-- it feels about for Link, through the door
				t += 0.05
				a = t * 1.4 + v.way
				me:put(vector.create(-v.way * 46, 6 + math.sin(a * 2) * 8, p.z + 24 + math.max(math.sin(a), 0) * 46))
				me:face(math.sin(a * 1.7) * 9)
			else
				if v.way < 0 then a = -a + math.pi end
				me:put(vector.create(0, math.max(math.cos(a), 0) * 26, p.z + math.sin(a) * 44))
				me:tilt(math.max(math.cos(a), 0) * -9, 0)
			end
			wait()
		end
	end
end
