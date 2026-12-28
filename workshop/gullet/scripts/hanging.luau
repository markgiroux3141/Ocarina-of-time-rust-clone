-- what hangs from the beam. All of them sway a little. Two of them aren't finished
function on_start(me)
	local t, kick = math.random() * 6, 0
	local spot = me:home() - vector.create(0, 90, 0)
	while true do
		local l = link:pos()
		local d = vector.magnitude(vector.create(l.x - spot.x, 0, l.z - spot.z))
		if d > 700 then
			wait(0.5)
		else
			t += 0.05 * me.values.slow
			if d < 24 then kick = math.max(kick, 7) end
			if me.values.twitches == 1 and d < 120 and math.random() < 0.02 then
				kick = 10
				me:sound("NA_SE_EN_REDEAD_DAMAGE")
			end
			kick *= 0.95
			me:tilt(math.sin(t * 1.7) * (1.6 + kick), math.cos(t * 1.3) * 1.4 + math.sin(t * 19) * kick * 0.35)
			wait()
		end
	end
end
