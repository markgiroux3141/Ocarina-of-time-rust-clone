-- one of its two eyes: it sits where the head is (tenant.luau says how that is), and shuts for a while when a seed hits it.
-- `side`: 1 its right, -1 its left
local v = me.values
local function at(p, facing, lean, roll, x, y, z)
	-- leaning to its side, then forward, then the way it faces: as the game turns the body itself
	local r = math.rad(roll)
	x, y = x * math.cos(r) + y * math.sin(r), y * math.cos(r) - x * math.sin(r)
	local a = math.rad(lean)
	y, z = y * math.cos(a) - z * math.sin(a), z * math.cos(a) + y * math.sin(a)
	local f = math.rad(facing)
	return p + vector.create(math.sin(f) * z + math.cos(f) * x, y, -math.cos(f) * z + math.sin(f) * x)
end
function on_start(me)
	me:guard(true)
	me:lie_low(true)
	me:show(false)
	me:set("on", false)
	local out, shut, hung = 0, 0, false
	while true do
		local p = world.where("tenant")
		if not p then
			me:remove()
			return
		end
		local c = world.get("tenant.count")
		local state = math.floor(c / 1000000)
		local lean, facing = state == 5 and 0 or math.floor(c % 1000000 / 1000) - 90, c % 1000
		local hangs = state == 2 or state == 3
		if me:get("on") == 1 then
			-- it doesn't stay shut for ever, unless both are
			if world.get(v.other .. ".on") ~= 1 then
				shut += 1
				if shut > (v.shuts or 4.5) * 20 then me:set("on", false) end
			end
		else
			shut = 0
		end
		local want = (state == 1 or state == 2) and me:get("on") ~= 1
		out = math.clamp(out + (want and 0.09 or -0.22), 0, 1)
		local k = out * out * (3 - 2 * out)
		if hangs ~= hung then
			hung = hangs
			if hangs then me:body(-104, 0) else me:body(0, 104) end
		end
		me:lie_low(out < 0.6)
		me:show(out > 0.02)
		me:put(at(p, facing, lean, hangs and 180 or 0, 44 * v.side, 126, 82))
		me:scale(math.max(k, 0.02)) -- it swells out of its stump
		me:face(link:pos())
		me:tilt(hangs and 180 or lean * 0.5, 0)
		wait()
	end
end
function on_hit(me, by)
	if me:get("on") == 1 or by ~= "slingshot" and by ~= "arrow" then return end
	me:sound("NA_SE_EN_GOMA_DAM1")
	me:effect("dust", me:pos() + vector.create(0, 40, 0), 0.8)
	me:set("on", true)
end
