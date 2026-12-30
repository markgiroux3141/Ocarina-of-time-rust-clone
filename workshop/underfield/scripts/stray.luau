-- a young one out of the Whorl, with nobody to tell it to bite: it hops about where it is, and away from Link
function on_start(me)
	local home = me:home()
	while true do
		local to, n
		if me:near_link(95) then
			local d = me:pos() - link:pos()
			d = vector.create(d.x, 0, d.z)
			to, n = me:pos() + d / math.max(1, vector.magnitude(d)) * 60, 26
			if vector.magnitude(to - home) > (me.values.roams or 70) * 1.8 then to = home end
		else
			me:play("idle")
			wait(math.random(10, 50) / 10)
			local a, r = math.random() * 6.283, math.random() * (me.values.roams or 70)
			to, n = home + vector.create(math.sin(a) * r, 0, math.cos(a) * r), 60
		end
		me:play("walk", 0.8)
		for _ = 1, n do
			if me:step_to(vector.create(to.x, me:pos().y, to.z), 34, 200) < 4 then break end
			wait()
		end
		wait()
	end
end
function on_hit(me) me:sound("NA_SE_EN_GOMA_BJR_DAM1") end
