-- Somebody who carries things there and back: along `path`, a while at its end, and back again. Waits when Link's in the way
local v = me.values
local said, talking = 0, false

local function along(me, a, b)
	-- whether Link stands right before it
	local d, l = b - a, link:pos() - a
	local n = math.sqrt(d.x * d.x + d.z * d.z)
	if n < 1 then return false end
	local ahead, aside = (l.x * d.x + l.z * d.z) / n, (l.x * d.z - l.z * d.x) / n
	return ahead > 0 and ahead < v.room and math.abs(aside) < v.room * 0.6 and math.abs(l.y) < 90
end

function on_start(me)
	local P = {}
	for _, p in me:path() do table.insert(P, p) end
	local i, way = 1, 1
	while true do
		local p, walking = P[i], false
		while true do
			if talking or along(me, me:pos(), p) then
				if walking then me:play("idle") end
				walking = false
				wait(0.2)
			else
				if not walking then me:play("walk", v.speed / v.pace) end
				walking = true
				if me:step_to(p, v.speed, 110) < 3 then break end
				if v.step and me:near_link(300) and math.random() < 0.035 then me:sound(v.step) end
				wait()
			end
		end
		if i + way > #P or i + way < 1 then
			way = -way
			me:play("idle")
			local t = 0
			while t < (v.stays or 6) do
				t += 0.1
				wait(0.1)
			end
		end
		i += way
	end
end

function on_talk(me)
	talking = true
	me:sound(v.voice)
	me:turn_to(link:pos(), 200)
	me:play("talk")
	said = math.min(said + 1, #v.says)
	me:say(v.says[said])
	me:play("idle")
	talking = false
end
