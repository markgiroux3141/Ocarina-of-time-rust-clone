-- its bulk, which Link can't walk through and nothing cuts, and (`lids`) its shut eyes. Both only follow it
local v = me.values
function on_start(me)
	me:show(false)
	local home = me:home()
	while true do
		local p = world.where("tenant")
		if not p or world.is("tenant.beaten") then
			me:remove()
			return
		end
		local c = world.get("tenant.count")
		local state = math.floor(c / 1000000)
		if v.lids then
			local lean, facing = math.floor(c % 1000000 / 1000) - 90, c % 1000
			me:put(p)
			me:face(facing)
			if state == 5 then
				-- they go down with it (tenant.luau's on_beaten), and back into its head
				local k = math.floor(c % 1000000 / 1000) / 100
				lean = 0
				local f, gone = math.rad(facing), math.min(k / 0.4, 1)
				me:put(p - vector.create(math.sin(f) * 80, 45, -math.cos(f) * 80) * gone)
				me:scale(vector.create(1 + 0.16 * k, 1 - 0.93 * k, 1 + 0.1 * k))
			end
			me:tilt(lean, 0)
			me:show(state == 0 or state == 4 or state == 5 and c % 1000000 < 40000 or state == 1 and world.get("eye_l.on") == 1 and world.get("eye_r.on") == 1)
		else
			local f = math.rad(c % 1000)
			local back = v.back or 0
			p -= vector.create(math.sin(f), 0, -math.cos(f)) * back
			me:put(state >= 2 and home - vector.create(0, 2000, 0) or p)
		end
		wait()
	end
end
function on_hit(me)
	if not v.lids then me:sound("NA_SE_IT_SHIELD_REFLECT_SW") end
end
