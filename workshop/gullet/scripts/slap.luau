-- a guest's arm. It goes up, waits, and tries to swat what runs about on the table
function on_start(me)
	local v, home = me.values, me:home()
	local function at(up) me:tilt(0, -v.side * up) end
	at(58)
	wait(v.late)
	while true do
		if me:link_distance() > 900 then
			wait(0.4)
		else
			for i = 1, math.floor(v.rests * 20) do
				at(58 + math.sin(i * 0.3) * 1.5)
				wait()
			end
			-- it draws back first
			me:sound("NA_SE_EN_MGANON_UNARI")
			for i = 1, 11 do
				at(58 + i * 1.4 + (i % 2) * 2)
				wait()
			end
			local up, fast = 73, 0
			while up > 0 do
				fast += 7
				up = math.max(up - fast, 0)
				at(up)
				wait()
			end
			me:sound("NA_SE_EV_STONE_BOUND")
			local far = me:link_distance()
			if far < 700 then world.shake(far < 350 and 7 or 3, 0.35) end
			me:effect("dust", home + vector.create(v.side * 210, 6, 0), 1)
			for i = 1, 9 do
				-- the game's x is the other way round
				local d = link:pos() - home
				if i < 5 and math.abs(d.z) < 58 and math.abs(d.x - v.side * 206) < 105 and d.y < 70 and d.y > -20 then link:hurt(1) end
				wait()
			end
			wait(0.35)
			while up < 58 do
				up += 3
				at(up)
				wait()
			end
		end
	end
end
