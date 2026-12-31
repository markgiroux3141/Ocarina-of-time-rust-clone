-- A guard who puts up with one so long: after the last of what he says he throws one out, at `out`
local v = me.values
local said = 0

function on_start(me)
	me:play("idle")
end

function on_talk(me)
	me:turn_to(link:pos(), 200)
	me:play("talk")
	said += 1
	me:say(v.says[said])
	if said == #v.says then
		me:sound(v.shout)
		world.shake(3, 0.4)
		me:play("talk", 1.6)
		wait(0.5)
		link:go_to(v.out)
		return
	end
	me:play("idle")
end
