-- a cupboard's door. opens: degrees; with: the other door, which this one follows
local function swing(me, from, to)
	for i = 1, 14 do
		local t = i / 14
		me:face(from + (to - from) * t * t * (3 - 2 * t))
		wait()
	end
end
function on_start(me)
	me:button("open")
	local home, far, open = me:facing(), me.values.opens or 100, false
	while true do
		local on
		if me.values.with then on = world.get(me.values.with .. ".on") else on = me:get("on") end
		if (on == 1) ~= open then
			open = not open
			if not me.values.with then me:sound("NA_SE_EV_WOODDOOR_OPEN") end
			if open then swing(me, home, home + far) else swing(me, home + far, home) end
		end
		wait()
	end
end
function on_talk(me)
	if me.values.with then return end
	me:set("on", me:get("on") ~= 1)
	wait(0.8)
end
