-- the shell's own music again, once the one who lived here is gone and Link has left its chamber
function on_start(me)
	if world.is("tenant.beaten") then return end
	wait_until(function() return world.is("tenant.beaten") end)
	wait_until(function() return not me:near_link(me.values.far) end)
	world.music()
end
