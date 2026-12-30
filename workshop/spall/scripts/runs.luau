-- Somebody small in the hoist's wheel: walks the way it's to turn, and stops when there's something to say. `on`: walking
local v = me.values
local said, talking = 0, false

function on_start(me)
	local ahead = me:facing()
	while true do
		local up = world.get(v.wheel .. ".on") ~= 0
		local way = up and ahead or (ahead + 180) % 360
		if not talking then
			me:play("idle")
			me:turn_to(way, 260)
		end
		if not talking then me:play("walk", 1) end
		while not talking and (world.get(v.wheel .. ".on") ~= 0) == up do
			me:set("on", 1)
			wait()
		end
		me:set("on", 0)
		if not talking then
			me:play("idle")
			wait(2.5)
		end
		while talking do wait() end
	end
end

function on_talk(me)
	talking = true
	me:set("on", 0)
	me:sound(v.voice)
	me:turn_to(link:pos(), 260)
	me:play("talk")
	said = math.min(said + 1, #v.says)
	me:say(v.says[said])
	me:play("idle")
	talking = false
end
