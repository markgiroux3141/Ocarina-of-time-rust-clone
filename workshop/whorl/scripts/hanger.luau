-- a snail that holds on overhead. A seed, and it pulls in, lets go and falls: `stone` is what it is afterwards, on the spot
-- `seat` below. While nobody shoots it it looks after Link
function on_start(me)
	local v, home = me.values, me:home()
	if me:get("on") == 1 then
		me:show(false)
		me:put(home - vector.create(0, 3000, 0))
		return
	end
	local t = math.random() * 6
	me:body(-88, 0) -- its shell, not what holds it to the roof
	while me:get("count") ~= 1 do
		t += 0.05
		me:step_to(link:pos(), 0, 40)
		me:tilt(3 * math.sin(t * 1.3), 4 * math.sin(t * 0.9))
		me:scale(vector.create(1 + 0.02 * math.sin(t * 2), 1 - 0.03 * math.sin(t * 2), 1 + 0.02 * math.sin(t * 2)))
		wait()
	end
	-- it pulls itself together, shivers, and can't hold on
	for i = 1, 9 do
		me:scale(vector.create(1 + 0.02 * i, 1 - 0.03 * i, 1 + 0.02 * i))
		me:tilt(math.sin(i * 2.4) * 5, math.cos(i * 2.1) * 5)
		wait()
	end
	me:sound("NA_SE_EN_STALTU_DOWN")
	local p, fast = home, 0
	while p.y > v.seat do
		fast += 3.2
		p = vector.create(p.x, math.max(v.seat, p.y - fast), p.z)
		me:put(p)
		me:scale(1)
		me:tilt(0, 0)
		wait()
	end
	world.shake(3, 0.4)
	me:sound("NA_SE_EV_STONE_BOUND")
	me:effect("dust", p, 1.4)
	me:set("on", true)
	me:show(false)
	me:put(home - vector.create(0, 3000, 0))
end
function on_hit(me, by)
	if me:get("on") == 1 or me:get("count") == 1 or by ~= "slingshot" and by ~= "arrow" then return end
	me:sound("NA_SE_EN_OCTAROCK_DEAD1")
	me:set("count", 1)
end
