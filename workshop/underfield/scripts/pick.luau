-- Something that lies there to be taken: a thing of Link's own, once
function on_start(me)
	me:button("grab")
	if me.values.had and world.is(me.values.had) then
		me:remove()
	end
end

function on_talk(me)
	me:say(me.values.says)
	world.set(me.values.had, 1)
	me:show(false)
	me:give(me.values.gives)
	me:remove()
end
