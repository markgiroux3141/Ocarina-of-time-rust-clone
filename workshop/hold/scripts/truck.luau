-- The truck on its turntable. `lever`: a number; which of `tracks` it points down is its remainder. It takes whoever has stood on it a moment to
-- the track's other end, and back from there; and it comes to him if he's at an end where it isn't
local v = me.values
local tracks = {}

for i, t in v.tracks do
	local points, long = {}, { 0 }
	for j, p in t do
		points[j] = vector.create(p[1], p[2], p[3])
		if j > 1 then long[j] = long[j - 1] + vector.magnitude(points[j] - points[j - 1]) end
	end
	tracks[i] = { points = points, long = long, all = long[#long] }
end

-- where it is so far along, and which way it points
local function there(t, s)
	local j = 2
	while j < #t.long and t.long[j] < s do j += 1 end
	local a, b = t.points[j - 1], t.points[j]
	local d = b - a
	return a + d * ((s - t.long[j - 1]) / math.max(t.long[j] - t.long[j - 1], 0.001)), math.deg(math.atan2(d.x, -d.z)) % 360
end

local faces = 0
local function turn(to, most)
	local d = (to - faces + 180) % 360 - 180
	faces += math.clamp(d, -most, most)
	me:face(faces % 360)
	return math.abs(d) <= most
end

local function ride(t, from, to)
	local s, speed, way = from, 0, to > from and 1 or -1
	me:sound("NA_SE_EV_STONE_BOUND")
	while s ~= to do
		local left = math.abs(to - s)
		speed = math.min(speed + 0.7, v.pace / 20, math.max(1.5, left * 0.09))
		s = left <= speed and to or s + way * speed
		local p, f = there(t, s)
		me:put(p)
		turn(f, 8)
		me:hum("NA_SE_EV_BRIDGE_OPEN")
		wait()
	end
	me:sound("NA_SE_EV_STONE_BOUND")
end

local function near(p, how)
	local l = link:pos()
	return math.abs(l.y - p.y) < 90 and vector.magnitude(vector.create(l.x - p.x, 0, l.z - p.z)) < how
end

function on_start(me)
	local at, far = 1, false
	local function choose(k)
		if k == at then return end
		at = k
		local _, f = there(tracks[k], 1)
		me:sound("NA_SE_EV_STONE_BOUND")
		while not turn(f, 4) do wait() end
	end
	local _, f = there(tracks[1], 1)
	faces = f
	me:face(f)
	while true do
		local t = tracks[at]
		if me:link_on() then
			wait(0.7)
			if me:link_on() then
				ride(t, far and t.all or 0, far and 0 or t.all)
				far = not far
				wait_until(function() return not me:link_on() end)
			end
		elseif not far then
			choose(world.get(v.lever) % #tracks + 1)
			for k, o in tracks do
				if near(o.points[#o.points], 420) then
					choose(k)
					ride(o, 0, o.all)
					far = true
				end
			end
		elseif near(tracks[1].points[1], 700) then
			ride(t, t.all, 0)
			far = false
		end
		wait(0.1)
	end
end
