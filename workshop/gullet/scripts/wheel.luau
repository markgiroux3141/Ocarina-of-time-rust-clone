-- turns with the platform that hangs from it
function on_start(me)
	local name = "platform_" .. math.floor(me.values.of)
	while true do
		local p = world.where(name)
		if p then me:tilt(math.deg(p.y / 44), 0) end
		wait()
	end
end
