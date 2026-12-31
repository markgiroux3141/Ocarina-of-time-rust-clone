-- The Goron `pet` as he rolls away, round the pit and out of sight. Until then there's nothing to see
function on_start(me)
	local v = me.values
	me:show(false)
	if world.get(v.pet .. ".on") == 1 then me:remove() return end
	while world.get(v.pet .. ".count") ~= 1 do wait(0.1) end
	local p = me:home()
	local r, a = math.sqrt(p.x * p.x + p.z * p.z), math.atan2(p.x, -p.z)
	local to, speed, turned = r - v.out, 0, 0
	me:show(true)
	for t = 1, 240 do
		speed = math.min(speed + 0.5, 13)
		r = math.max(to, r - speed * 0.5)
		a += v.way * speed / r
		turned += speed / 26
		local lift = 26 + (t % 9 < 3 and speed * 0.25 or 0)
		me:put(vector.create(r * math.sin(a), p.y + lift, -r * math.cos(a)))
		me:face(math.deg(a) + 90 * v.way)
		me:tilt(math.deg(turned) % 360, 0)
		if t % 6 == 0 then me:effect("dust", me:pos() - vector.create(0, lift, 0), 0.5) end
		if t % 9 == 0 then me:sound("NA_SE_EN_GOLON_LAND_BIG") end
		if t > 60 and (me:link_distance() > 1300 or not me:seen()) then break end
		wait()
	end
	me:effect("dust")
	me:remove()
end
