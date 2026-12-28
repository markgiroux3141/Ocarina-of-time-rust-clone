-- the door out of the bedroom goes back to the top of the stairs, and the place remembers
function on_start(me)
	wait_until(function() return me:near_link(40) end)
	world.set("loops", world.get("loops") + 1)
end
