-- hangs from the head, and opens
function on_start(me)
	local v, open, said = me.values, 0, false
	local neck = me:home() - vector.create(v.jx, v.jy, v.jz)
	while true do
		local n = world.get("lift.count")
		local want = n == 2 and 30 or (n == 3 and 38 or 0)
		if n == 2 and not said then
			said = true
			wait(1.6)
			me:sound("NA_SE_EN_MGANON_ROAR")
			world.shake(8, 2.5)
		elseif n == 0 then
			said = false
		end
		open += (want - open) * (want > open and 0.16 or 0.05)
		local tilt = world.get("great_tilt") / 10
		local a = math.rad(tilt)
		me:put(neck + vector.create(v.jx, v.jy * math.cos(a) + v.jz * math.sin(a), v.jz * math.cos(a) - v.jy * math.sin(a)))
		me:tilt(tilt + open + (open > 20 and math.random() * 1.5 or 0), 0)
		wait()
	end
end
