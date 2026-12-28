-- the host. `count`: 0 he waits, 1 he speaks, 2 he shows what's under his hands
function on_start(me)
	local v = me.values
	me:tilt(6, 0)
	wait_until(function() return link:pos().z > v.at and link:pos().z < v.at + 260 end)
	local p = me:pos()
	world.sound("NA_SE_EN_GANON_BREATH")
	world.watch(vector.create(40, 74, p.z - 420), p + vector.create(0, -40, 0), 3.6)
	for i = 1, 40 do
		me:tilt(6 + i * 0.35, math.sin(i * 0.5) * 0.8)
		wait()
	end
	me:set("count", 1)
	me:sound("NA_SE_EN_MGANON_ROAR")
	world.shake(6, 1.6)
	wait(1.8)
	me:say("You're late.\nWe started without you.\n\nDo come in.")
	me:set("count", 2)
	local t = 0
	while true do
		t += 0.05
		me:tilt(20 + math.sin(t * 0.9) * 2, math.sin(t * 0.6) * 3)
		wait()
	end
end
