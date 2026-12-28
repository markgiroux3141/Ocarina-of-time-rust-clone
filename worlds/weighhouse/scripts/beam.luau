-- The beam of the great scales, and the needle on its dial: they lean as the two pans hang.
-- values: most (degrees, with one pan at the top and the other at the bottom)

function on_start(me)
	while true do
		local west, east = world.where("pan_w"), world.where("pan_e")
		if west and east then
			me:tilt(0, (west.y - east.y) / 720 * me.values.most)
		end
		wait()
	end
end
