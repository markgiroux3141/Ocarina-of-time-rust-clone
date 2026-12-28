-- a candle's flame: it leans, shrinks and now and then nearly goes out
function on_start(me)
	local size, low = me.values.size, 0
	while true do
		if me:link_distance() < 900 then
			if math.random() < 0.01 then low = 12 end
			local k = size * (low > 0 and 0.45 or 1)
			low -= 1
			me:scale(vector.create(k * (0.85 + math.random() * 0.3), k * (0.8 + math.random() * 0.45), k * (0.85 + math.random() * 0.3)))
			me:tilt(math.random(-7, 7), math.random(-7, 7))
			wait(0.1)
		else
			wait(1)
		end
	end
end
