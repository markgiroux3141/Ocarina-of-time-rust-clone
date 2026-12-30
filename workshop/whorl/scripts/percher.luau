-- the snail in its cup over the water: shot, it pulls in, tips over the edge (px, pz: which way) and goes down like a stone
function on_start(me)
	local v, home = me.values, me:home()
	if me:get("on") == 1 then me:remove() return end
	local t = 0
	while me:get("count") ~= 1 do
		t += 0.05
		me:step_to(link:pos(), 0, 40)
		me:tilt(3 * math.sin(t), 3 * math.sin(t * 0.8))
		wait()
	end
	for i = 1, 8 do
		me:tilt(math.sin(i * 2.4) * 9, math.cos(i * 2.1) * 9)
		wait()
	end
	local a = link:pos()
	world.watch(vector.create(v.fx, v.fy, v.fz), vector.create(v.tx, v.ty, v.tz), 6)
	local p, up, turn = home, 9, 0
	while p.y > v.bottom do
		up -= 1.5
		p += vector.create(v.px, up, v.pz)
		turn += 11
		me:put(p)
		me:tilt(turn, 0)
		if p.y < v.water and p.y - up >= v.water then
			me:sound("NA_SE_EV_BOMB_DROP_WATER")
			me:effect("splash", vector.create(p.x, v.water, p.z), 3)
		end
		if p.y < v.water then up = math.max(up, -12) end
		wait()
	end
	me:set("on", true)
	world.shake(5, 0.6)
	me:remove()
end
function on_hit(me, by)
	if me:get("count") == 1 or by ~= "slingshot" and by ~= "arrow" then return end
	me:sound("NA_SE_EN_OCTAROCK_DEAD1")
	me:set("count", 1)
end
