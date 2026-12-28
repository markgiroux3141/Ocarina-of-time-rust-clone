-- a fork, and somebody who's hungry
function on_start(me)
	local v, home = me.values, me:home()
	local up, x, z = v.up, 0, 0
	local function at() me:put(home + vector.create(x, up, z)) end
	at()
	wait(v.late)
	while true do
		if me:link_distance() > 800 then
			wait(0.4)
		else
			-- it follows for a while, as far as the arm will go
			for i = 1, math.floor(v.rests * 20) do
				local d = link:pos() - home
				if math.abs(d.z) < 200 then
					x += math.clamp(math.clamp(d.x, -36, 36) - x, -2.4, 2.4)
					z += math.clamp(math.clamp(d.z, -34, 34) - z, -2.4, 2.4)
				end
				at()
				wait()
			end
			for i = 1, 8 do
				up = v.up + i * 2
				at()
				wait()
			end
			local fast = 0
			while up > 0 do
				fast += 16
				up = math.max(up - fast, 0)
				at()
				wait()
			end
			me:sound("NA_SE_IT_SWORD_STRIKE_HARD")
			if me:link_distance() < 500 then world.shake(4, 0.25) end
			for i = 1, 8 do
				local d = link:pos() - me:pos()
				if i < 5 and math.abs(d.x) < 52 and math.abs(d.z) < 30 and d.y < 70 then link:hurt(1) end
				wait()
			end
			while up < v.up do
				up = math.min(up + 9, v.up)
				at()
				wait()
			end
		end
	end
end
