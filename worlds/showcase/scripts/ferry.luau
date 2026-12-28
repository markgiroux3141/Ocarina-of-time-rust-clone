-- A stone that goes from one end of its path to the other and back, and waits at each for Link to get on.
-- values: speed (a second), rests (seconds at each end)

function on_start(me)
	local ends = me:path()
	while true do
		for _, there in ends do
			me:go_to(there, me.values.speed)
			wait(me.values.rests)
		end
	end
end
