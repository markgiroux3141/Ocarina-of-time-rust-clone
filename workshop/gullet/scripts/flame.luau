-- a candle's flame: it burns by itself; now and then a draught nearly puts it out
function on_start(me)
	local size = me.values.size
	me:scale(size)
	while true do
		wait(0.5)
		if me:link_distance() < 900 and math.random() < 0.05 then
			for i = 1, 24 do
				me:scale(size * (1 - 0.55 * math.sin(math.pi * i / 24)))
				wait(0.05)
			end
			me:scale(size)
		end
	end
end
