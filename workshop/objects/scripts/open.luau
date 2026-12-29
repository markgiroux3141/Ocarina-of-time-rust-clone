-- a lid that opens when Link asks it to. opens: how far; gives: what's in it, once; says: when there's nothing left
local function creak(me, from, to, time)
	local n = math.floor(time * 20)
	for i = 1, n do
		local t = i / n
		t = t * t * (3 - 2 * t)
		me:tilt(from + (to - from) * t, 0)
		wait()
	end
end
function on_start(me)
	local open = me:get("on") == 1
	if open then me:tilt(me.values.opens or 105, 0) end
	me:button(if open then "check" else "open")
end
function on_talk(me)
	if me:get("on") == 1 then
		me:say(me.values.says or "It's empty.")
		return
	end
	me:sound(me.values.sound or "NA_SE_EV_TBOX_OPEN")
	creak(me, 0, me.values.opens or 105, me.values.time or 1.4)
	me:button("check")
	me:set("on", true)
	if me.values.gives then me:give(me.values.gives) end
end
