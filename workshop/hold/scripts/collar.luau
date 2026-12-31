-- Round his neck, wherever that is just now
function on_start(me)
	local pet = me.values.pet
	while world.get(pet .. ".on") ~= 1 do
		if me:link_distance() < 1500 then
			local neck, chest = world.where(pet, 17), world.where(pet, 10)
			if neck then
				local d, f = vector.normalize(neck - chest), math.rad(me:facing())
				local ahead, side = d.x * math.sin(f) - d.z * math.cos(f), -d.x * math.cos(f) - d.z * math.sin(f)
				me:put(neck - d * me.values.low)
				me:tilt(math.deg(math.atan2(ahead, d.y)) * 0.6, -math.deg(math.asin(side)))
			end
		end
		wait()
	end
	me:remove()
end
