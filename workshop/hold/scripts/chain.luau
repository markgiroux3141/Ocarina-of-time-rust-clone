-- From the wall to his neck: 100 long as it's made, and hangs the deeper the nearer he is
function on_start(me)
	local pet, from = me.values.pet, me:home()
	while world.get(pet .. ".on") ~= 1 do
		if me:link_distance() < 1500 then
			local neck = world.where(pet, 17)
			if neck then
				neck -= vector.normalize(neck - world.where(pet, 10)) * me.values.low
				local d = neck - from
				local flat = math.sqrt(d.x * d.x + d.z * d.z)
				local long = math.max(vector.magnitude(d) - 15, 20)
				me:face(neck)
				me:tilt(-math.deg(math.atan2(d.y, flat)), 0)
				me:scale(vector.create(1, math.clamp(1.6 - long / 100, 0.4, 1.5), long / 100))
			end
		end
		wait()
	end
	me:remove()
end
