-- At the gate. After what he has to say he offers what's on trial: a watch on the third ring that throws people out. `on` is whether it does
local v = me.values
local said = 0

function on_talk(me)
	me:turn_to(link:pos(), 160)
	me:play("talk")
	said = math.min(said + 1, #v.says)
	me:say(v.says[said])
	if me:get("on") == 1 then
		if me:ask("Had enough of the watch?", { "I like them", "Call them off" }) == 2 then
			me:set("on", 0)
			me:say("They'll look the other way. They mostly do.")
		end
	else
		me:say("There's a watch on the third ring. They like to throw people out.")
		if me:ask("Shall I tell them you're here?", { "Don't", "Tell them" }) == 2 then
			me:set("on", 1)
			me:say("If one of them shouts, get behind something.\n\nOr don't. It's a short day down there.")
		end
	end
	me:play("idle")
end
