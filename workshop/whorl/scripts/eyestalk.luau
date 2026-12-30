-- an eye on a stalk. It follows Link about, and shuts for good once it's shot. It goes in when he's nearer than `shy`, while he
-- stands lower than `over`, now and then by itself (`peeks`: seconds out, `rests`: seconds in), and until `needs` holds. `late`: the first time it's shown, seen from
-- `fx`, `fy`, `fz`, so many seconds after that (and after Link has gone `moves` from where he was)
local function shut(me, home)
	me:go_to(home - vector.create(0, 104, 0), 420)
end
function on_start(me)
	local v, home = me.values, me:home()
	if me:get("on") == 1 then
		me:put(home - vector.create(0, 104, 0))
		me:show(false)
		return
	end
	local out, t, since = true, 0, 0
	if v.needs and not world.is(v.needs) then
		me:put(home - vector.create(0, 104, 0))
		out = false
	end
	while me:get("on") ~= 1 do
		local p = link:pos()
		local d = p - home
		local far = vector.magnitude(vector.create(d.x, 0, d.z))
		local free = (not v.needs or world.is(v.needs)) and (not v.over or p.y > v.over)
		since += 1
		if v.peeks then
			-- it looks out for a while, and has a rest
			local round = math.floor((v.peeks + v.rests) * 20)
			free = free and t % round < v.peeks * 20
		end
		me:face(p)
		if out and (far < v.shy or not free) then
			me:sound("NA_SE_EN_OCTAROCK_SINK")
			shut(me, home)
			out = false
		elseif not out and free and far > v.shy + 40 then
			if v.late and me:get("count") == 0 then
				-- the first time it comes out it's shown, once the water has gone
				me:set("count", 1)
				if v.moves then
					-- not while he holds up what he's just been given
					local from = link:pos()
					wait_until(function() return vector.magnitude(link:pos() - from) > v.moves end)
				end
				wait(v.late)
				world.watch(vector.create(v.fx, v.fy, v.fz), home + vector.create(0, 40, 0), 3)
				wait(0.7)
				me:sound("NA_SE_EN_OCTAROCK_FLOAT")
			end
			me:go_to(home, 200)
			out = true
		end
		t += 1
		if out then me:tilt(3 * math.sin(t * 0.09), 4 * math.sin(t * 0.061)) end
		wait()
	end
	me:tilt(0, 0)
	shut(me, home)
	me:show(false)
end
function on_hit(me, by)
	if me:get("on") == 1 or by ~= "slingshot" and by ~= "arrow" then return end
	me:sound("NA_SE_EN_OCTAROCK_DEAD1")
	me:effect("dust", me:pos() + vector.create(0, 60, 0), 0.6)
	me:set("on", true)
end
