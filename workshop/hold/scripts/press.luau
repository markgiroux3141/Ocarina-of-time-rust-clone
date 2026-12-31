-- One of the crushers over the belt: slowly up, a moment's grace, and down on whatever's there. `lift`, `long`: how high, and seconds a round;
-- `late`: which third of the round is its own; `wide`: half its width and depth
function on_start(me)
	local v = me.values
	local home = me:home()
	local function under()
		local l = link:pos() - home
		return math.abs(l.x) < v.wide[1] + 8 and math.abs(l.z) < v.wide[2] + 8 and math.abs(l.y) < 60
	end
	me:put(home + vector.create(0, v.lift, 0))
	wait(v.late * v.long / 3 + 0.05)
	while true do
		wait(v.long * 0.35)
		for i = 1, 4 do -- it shivers first
			me:put(home + vector.create(0, v.lift - (i % 2) * 5, 0))
			wait()
		end
		for i = 1, 5 do
			local y = v.lift * (1 - i * i / 25)
			if y < 60 and under() then link:hurt(1) end
			me:put(home + vector.create(0, y, 0))
			wait()
		end
		me:sound("NA_SE_EV_STONE_BOUND")
		if me:link_distance() < 600 then world.shake(2, 0.2) end
		wait(0.5)
		local up = math.floor(v.long * 20 * 0.35)
		for i = 1, up do
			me:put(home + vector.create(0, v.lift * i / up, 0))
			wait()
		end
	end
end
