-- the teeth over the way on. It chews
function on_start(me)
	local home, v = me:home(), me.values
	local function at(by) me:put(home - vector.create(0, by, 0)) end
	while true do
		if me:link_distance() > 900 then
			wait(0.5)
		else
			wait(1.5 + math.random() * 0.5)
			me:sound("NA_SE_EN_MGANON_BREATH")
			for i = 1, 10 do
				at(math.sin(i * 1.5) * 3)
				wait()
			end
			for _, k in { 0.2, 0.6, 1, 1, 1, 1, 0.9, 1 } do
				at(v.falls * k)
				if k == 1 and math.abs(link:pos().z - home.z) < 26 then link:hurt(1) end
				wait()
			end
			me:sound("NA_SE_EN_DEADHAND_BITE")
			for i = 1, 16 do
				at(v.falls * (1 - i / 16))
				wait()
			end
		end
	end
end
