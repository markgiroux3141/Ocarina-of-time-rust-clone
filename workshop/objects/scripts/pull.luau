-- a handle: pulled, it dips and says so to whatever is made to listen (its fact on). time: how long before it can be pulled again
function on_start(me) me:button("grab") end
function on_talk(me)
	if me:get("on") == 1 then return end
	me:set("on", true)
	me:tilt(35, 0)
	wait(me.values.time or 4)
	me:tilt(0, 0)
	me:set("on", false)
end
