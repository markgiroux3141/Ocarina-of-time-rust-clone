-- out over the great one's head, to the door at the very top. It's boarded up behind Link, and it all begins again
function on_start(me)
	wait_until(function() return me:near_link(40) end)
	world.set("loops", 0)
end
