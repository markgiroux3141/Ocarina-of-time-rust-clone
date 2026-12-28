-- The other pan of the toll scale: it rises as the first one sinks.

function on_start(me)
	while true do
		me:put(me:home() - vector.create(0, world.where("toll").y, 0))
		wait()
	end
end
