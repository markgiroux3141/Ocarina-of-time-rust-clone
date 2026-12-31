-- A way through one of the Tor's doors: A opens it, both halves swing (leaf.luau), and it leads to `to`
function on_start(me)
	me:button("open")
end

function on_talk(me)
	if me:get("on") == 1 then return end
	me:sound("NA_SE_EV_STONE_STATUE_OPEN")
	me:set("on", true)
	wait(0.35)
	me:effect("dust", me:pos(), 0.25)
	wait(0.65)
	link:go_to(me.values.to)
end
