-- what a spitter spits: `on` while it flies. Off a shield it goes the way the shield faces, as a Deku Scrub's nut does: back to whoever
-- spat it only if it's held square to them, or to another of them that stands there (`also`)
local v = me.values
local REACH = 34 -- how far to the side of the middle of one it still hits: both their sizes
local function gone(me)
	me:sound("NA_SE_EN_OCTAROCK_BUBLE")
	me:effect("splash", me:pos(), 0.5)
	me:show(false)
	me:put(me:home())
	me:set("on", false)
end
function on_start(me)
	me:lie_low(true)
	me:show(false)
	local fast = (v.speed or 260) / 20
	while true do
		wait_until(function() return me:get("on") == 1 end)
		wait(v.after or 0.1)
		local from = world.where(v.from)
		if from then
			local to = link:pos() + vector.create(v.aside or 0, 22, 0)
			local a = from + vector.create(0, v.high or 38, 0)
			local d = to - a
			local way = d / math.max(vector.magnitude(d), 1)
			if v.spread then
				local c, s = math.cos(math.rad(v.spread)), math.sin(math.rad(v.spread))
				way = vector.create(way.x * c - way.z * s, way.y, way.x * s + way.z * c)
			end
			local p = a + way * (v.out or 34)
			me:put(p)
			me:face(p + way * 100)
			me:show(true)
			local back = false
			for i = 1, 60 do
				p += way * fast
				me:put(p)
				me:scale(vector.create(1 + 0.12 * math.sin(i), 1 - 0.12 * math.sin(i), 1.1))
				local went = me:strike(14, 28, 0.05, v.hurts or 0.5)
				if went == "blocked" then
					back = true
					break
				elseif went == "hit" then
					break
				end
				if i > 3 and not me:sees_link() and i % 3 == 0 then
					-- it's hit a wall, if nothing but wall lies between: from the middle of a room one always sees him
					break
				end
			end
			if back then
				local f = math.rad(link:shield())
				way = vector.create(math.sin(f), 0, -math.cos(f))
				me:sound("NA_SE_IT_SHIELD_REFLECT_SW")
				local quick, struck = fast * 1.5, nil
				for i = 1, 45 do
					p += way * quick
					for _, n in { v.from, v.also } do
						local at = world.where(n)
						local r = at and at + vector.create(0, 30, 0) - p
						local ahead = r and r.x * way.x + r.z * way.z
						if ahead and ahead > -quick then
							local aside = math.abs(r.x * way.z - r.z * way.x)
							-- only which way it goes is Link's to choose: it finds the height by itself
							if aside < 50 and ahead > quick then p += vector.create(0, r.y / ahead * quick, 0) end
							if aside < REACH and ahead < quick and math.abs(r.y) < 40 then struck = n end
						end
					end
					me:put(p)
					me:scale(vector.create(1 + 0.12 * math.sin(i), 1 - 0.12 * math.sin(i), 1.1))
					if struck then
						-- the tenant's hide only gets wet
						if struck ~= "tenant" then world.set(struck .. ".count", 1) end
						break
					end
					-- it flies straight from him, so where it doesn't see him there's a wall between
					if i > 2 and not me:sees_link() then break end
					wait()
				end
			end
		end
		gone(me)
		wait(0.3)
	end
end
