-- The rest of the rope: gone once its end is burnt.

function on_start(me)
	if not world.is("rope.on") then
		wait_until(function() return world.is("rope.on") end)
		wait(1.3)
	end
	me:remove()
end
