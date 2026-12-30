-- a ball full of seeds. Struck, it bursts, leaves some, and grows again: so nobody is ever left without
function on_start(me)
	local v, t = me.values, math.random() * 6
	while true do
		if me:get("count") == 1 then
			me:sound("NA_SE_EV_PLANT_BROKEN")
			me:effect("dust", me:pos() + vector.create(0, 30, 0), 1)
			me:drop(v.holds or "deku_seeds_5")
			for i = 1, 6 do
				me:scale(vector.create(1 + 0.1 * i, 1 - 0.15 * i, 1 + 0.1 * i))
				wait()
			end
			me:scale(0.1)
			wait(v.again or 14)
			for i = 1, 40 do
				local k = i / 40
				me:scale(0.1 + 0.9 * k * k * (3 - 2 * k))
				wait()
			end
			me:set("count", 0)
		end
		t += 0.05
		me:scale(vector.create(1 + 0.03 * math.sin(t * 2), 1 - 0.04 * math.sin(t * 2), 1 + 0.03 * math.sin(t * 2)))
		wait()
	end
end
function on_hit(me)
	if me:get("count") ~= 1 then me:set("count", 1) end
end
