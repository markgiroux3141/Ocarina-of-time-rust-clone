-- One of a row of stampers: lifted by the shaft, held a moment, let go. `lift`: how high; `long`: seconds a round; `late`: which third of it is his
function on_start(me)
	local v = me.values
	local home = me:home()
	wait(v.late * v.long / 3 + 0.05)
	while true do
		local up = math.floor(v.long * 20 * 0.6)
		for i = 1, up do
			me:put(home + vector.create(0, v.lift * i / up, 0))
			wait()
		end
		wait(0.15)
		for i = 1, 3 do
			me:put(home + vector.create(0, v.lift * (1 - i * i / 9), 0))
			wait()
		end
		me:sound("NA_SE_EV_STONE_BOUND")
		me:effect("dust", home + vector.create(0, 2, 22), 0.18)
		wait(v.long * 0.4 - 0.3)
	end
end
