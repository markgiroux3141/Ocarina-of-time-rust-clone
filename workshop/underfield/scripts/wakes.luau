-- For one figure as the clock strikes: until then it does this, afterwards chat.luau's figure in its place does the talking.
-- shows: from which stroke's count (strikes.luau) it's seen, gone: from which it isn't. path: it walks there, then turns to `faces`; lies: it lies down
local v = me.values
local function stage() return world.get("strikes.count") or 0 end

function on_start(me)
	if (v.shows or 0) > stage() then
		me:show(false)
		while (v.shows or 0) > stage() do
			wait(0.05)
		end
		me:show(true)
	end
	me:play("idle")
	if v.speed then
		wait(v.waits or 0)
		me:play("walk", 1)
		for _, point in me:path() do
			while me:step_to(point, v.speed, 260) > 3 do
				wait()
			end
		end
		me:play("idle")
	end
	if v.lies then
		me:turn_to(v.faces, 400)
		local a = me:pos()
		local to = vector.create(v.x, v.y, v.z)
		for i = 1, 16 do
			local k = i / 16
			me:tilt(v.lies * k, 0)
			me:put(a + (to - a) * k + vector.create(0, 26 * math.sin(k * math.pi), 0))
			wait()
		end
	elseif v.faces then
		me:turn_to(v.faces, 200)
	end
	while stage() < v.gone do
		wait(0.05)
	end
	me:remove()
end
