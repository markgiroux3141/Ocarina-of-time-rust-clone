-- the loose rock on the stub over the drowned chamber: it rocks, and grit falls from under it. A knock, and it goes over the edge,
-- through the cracked lid, and down the drain with the water. `size`: half as thick as it is; `ox`, `oz`: the way out from the wall;
-- `tip`: how far out it has to be to fall clear of the stub; `drain`: how far out the lid's hole is; `ex`...: where it lies afterwards
local v = me.values
local out = vector.create(v.ox, 0, v.oz)
local deg = math.pi / 180
local function rests(me)
	me:put(vector.create(v.ex, v.ey, v.ez))
	me:tilt(70, 25)
end
function on_start(me)
	local home, size = me:home(), v.size
	me:body(-size, size)
	if me:get("on") == 1 then rests(me) return end
	local t, lean, was, fell = 0, 0, 0, false
	while me:get("count") ~= 1 do
		t += 0.05
		-- over and back, with a rest between: it all but goes each time
		lean = 7 * math.sin(t * 2.6) * (0.55 + 0.45 * math.sin(t * 0.7))
		me:tilt(lean, 1.5 * math.sin(t * 1.9))
		me:put(home + out * (lean * deg * size))
		if lean > 4 and lean < was and me:near_link(620) then
			if not fell then
				fell = true
				me:sound("NA_SE_EV_BLOCK_SHAKE")
				me:effect("dust", home + out * 10 - vector.create(0, size + 4, 0), 0.4)
				me:effect("splash", vector.create(home.x, v.water, home.z) + out * (size + 8), 0.4)
			end
		elseif lean < 0 then
			fell = false
		end
		was = lean
		wait()
	end
	world.watch(vector.create(v.fx, v.fy, v.fz), vector.create(v.tx, v.ty, v.tz), 7)
	-- over the edge: slowly, then all at once
	local gone, need = lean * deg * size, v.tip - vector.magnitude(vector.create(home.x, 0, home.z))
	local fast, p = 0.6, home
	while gone < need do
		me:hum("NA_SE_EV_ROCK_SLIDE") -- (with me:sound it would never end)
		fast = math.min(fast * 1.22, 7)
		gone = math.min(need, gone + fast)
		lean = gone / size / deg
		p = home + out * gone - vector.create(0, 10 * (gone / need) ^ 3, 0)
		me:put(p)
		me:tilt(lean, 0)
		wait()
	end
	local down, spin = 4, 9
	while p.y > v.bottom do
		local wet = p.y - size < v.water
		down = wet and math.max(down - 3, 12) or down + 3.2
		spin = wet and math.max(spin - 1, 4) or spin
		local y = math.max(v.bottom, p.y - down)
		if not wet and y - size < v.water then
			me:sound("NA_SE_EV_BOMB_DROP_WATER")
			me:effect("splash", vector.create(p.x, v.water, p.z), 3)
		end
		p = vector.create(p.x, y, p.z) - out * (wet and 4 or 0)
		lean += spin
		me:put(p)
		me:tilt(lean, 0)
		wait()
	end
	me:set("on", true)
	me:sound("NA_SE_EV_STONE_BOUND")
	world.shake(6, 0.8)
	-- down the drain
	for i = 1, 26 do
		local go = 3 + i * 0.35
		p -= out * go
		lean -= go / size / deg
		me:put(p)
		me:tilt(lean, 0)
		wait()
	end
	rests(me)
end
function on_hit(me, by)
	if me:get("count") == 1 then return end
	me:sound("NA_SE_EV_STONE_BOUND")
	me:effect("dust", me:pos(), 0.8)
	me:set("count", 1)
end
