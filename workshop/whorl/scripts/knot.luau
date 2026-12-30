-- the small snail that holds the ladder: anything makes it let go
function on_start(me)
	if me:get("on") == 1 then me:remove() return end
	local home, t = me:home(), 0
	while me:get("on") ~= 1 do
		t += 0.05
		me:tilt(4 * math.sin(t), 5 * math.sin(t * 0.8))
		wait()
	end
	local p, fast = home, 4
	for i = 1, 24 do
		fast -= 2
		p += vector.create(me.values.px, fast, me.values.pz)
		me:put(p)
		me:tilt(i * 14, 0)
		wait()
	end
	me:remove()
end
function on_hit(me, by)
	if me:get("on") == 1 then return end
	me:sound("NA_SE_EN_OCTAROCK_DEAD1")
	me:set("on", true)
end
