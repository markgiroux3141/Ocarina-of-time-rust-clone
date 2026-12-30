-- Ambrose, once the clock has struck: he said he would, and he does. The gate (cage_gate.luau) opens by the fact `cage_open`
local v = me.values
local busy, said = false, 0

function on_start(me)
	me:play("idle")
	if world.is("cage_open") then
		me:put(vector.create(v.x, v.y, v.z))
	end
	while true do
		if not busy then
			me:play("idle")
			if me:near_link(150) then
				me:step_to(link:pos(), 0, 60)
			end
		end
		wait()
	end
end

function on_talk(me)
	busy = true
	me:turn_to(link:pos(), 160)
	me:play("talk")
	if not world.is("cage_open") then
		me:say(v.first)
		me:play("walk")
		for _, point in me:path() do
			while me:step_to(point, 42, 200) > 2 do
				wait()
			end
		end
		me:turn_to(v.gate, 160)
		world.watch(vector.create(-6, -140, 120), vector.create(84, -160, 44), 6.5)
		me:begin("unlock")
		wait(1.6)
		me:sound("NA_SE_EV_CHAIN_KEY_UNLOCK_B")
		wait(1.2)
		world.set("cage_open", 1)
		wait(1.4)
		me:play("walk")
		while me:step_to(vector.create(v.x, v.y, v.z), 42, 200) > 2 do
			wait()
		end
		me:play("idle")
		wait(0.6)
		me:turn_to(link:pos(), 160)
		me:play("talk")
		me:say(v.after)
	elseif world.is("has kokiri_sword") then
		me:say(v.done)
	else
		me:say(v.waits)
	end
	me:play("idle")
	busy = false
end
