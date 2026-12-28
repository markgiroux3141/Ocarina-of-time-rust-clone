-- The beam of the toll scale: it leans as the pan sinks.

function on_start(me)
	while true do
		me:tilt(0, math.deg(math.asin((world.where("toll").y) / 70)))
		wait()
	end
end
