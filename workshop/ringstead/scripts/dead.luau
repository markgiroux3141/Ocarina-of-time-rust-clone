-- One of the dead. It lies where it lay down last, or in its niche (`laid`), until the Piper plays (`piper.on`) and Link is near;
-- it's up for as long as the tune goes on, and when he stops for breath it falls down where it is. After the Piper is beaten nothing
-- lets them lie any more, until somebody plays the tune to its end (`hush.on`).
-- `ring`: one of those round the queen's tomb. They get up by turns, and only for the Piper; `again`: so many cuts put it down for this
-- once, but it can't be beaten
local v = me.values
local cuts = 0
local function flat(p) return vector.create(p.x, 0, p.z) end
local function up()
	if world.is("hush.on") then return false end
	if not v.ring then return world.is("piper.on or piper.beaten") end
	if not world.is("piper.on") or v.again and cuts >= v.again then return false end
	local n = world.get("piper.count")
	return n % 3 + 1 == v.ring or n >= 100 and (n + 1) % 3 + 1 == v.ring
end
local function hold(me, seconds) -- false if it's let go of meanwhile
	for _ = 1, math.floor(seconds * 20 + 0.5) do
		if not up() then return false end
		wait()
	end
	return true
end
local function rises(me)
	me:sound("NA_SE_EN_STALKID_WALK")
	if v.laid then
		-- out of the wall, feet first
		local from, to = me:pos(), vector.create(v.x, v.y, v.z)
		me:begin("getup")
		local way = to - from
		local turn = math.deg(math.atan2(way.x, -way.z))
		for i = 1, 36 do
			local k = math.clamp((i - 7) / 18, 0, 1)
			k = k * k * (3 - 2 * k)
			local y = from.y + (to.y - from.y) * k * k + 6 * math.sin(math.pi * k)
			me:put(vector.create(from.x + way.x * k, y, from.z + way.z * k))
			if i > 5 then me:step_to(me:pos() + flat(way) * 0.001 + vector.create(way.x, 0, way.z), 0, 130) end
			if i == 25 then me:sound("NA_SE_EN_STAL_WALK") end
			wait()
		end
		v.laid = false
	else
		me:begin("rise")
		for i = 1, 30 do
			if i == 16 then me:sound("NA_SE_EN_STAL_WALK") end
			wait()
		end
	end
	me:lie_low(false)
	me:play("idle")
end
local function falls(me)
	me:lie_low(true)
	me:sound("NA_SE_EN_STAL_DEAD")
	me:begin("fall")
	wait(0.45)
	me:effect("dust", me:pos(), 0.7)
	wait(0.35)
	me:play("heap")
end
local function fights(me)
	local cool, step = 8, 0
	while up() do
		local d = me:link_distance()
		cool -= 1
		if d > (v.leash or 460) then
			me:play("idle")
			wait()
		elseif d < 58 and cool <= 0 then
			me:begin("raise")
			me:sound("NA_SE_EN_STAL_WARAU")
			for _ = 1, 14 do
				me:step_to(link:pos(), 0, 200)
				if not hold(me, 0.05) then return end
			end
			me:begin("blow")
			me:sound("NA_SE_EN_STALKID_ATTACK")
			if not hold(me, 0.1) then return end
			me:strike(54, 40, 0.15)
			if not hold(me, 0.85) then return end
			cool = math.random(12, 26)
			me:play("idle")
		elseif d < 50 then
			me:play("idle")
			me:step_to(link:pos(), 0, 160)
			wait()
		else
			me:play("walk", 1.1)
			me:step_to(link:pos(), v.speed or 50, 170)
			step += 1
			if step % 13 == 0 then me:sound("NA_SE_EN_STALKID_WALK") end
			wait()
		end
	end
end
function on_start(me)
	me:lie_low(true)
	me:play(v.laid and "laid" or "heap")
	while true do
		wait_until(function() return up() and me:near_link(v.wakes or 240) end)
		wait((v.late or 0) + 0.05)
		if up() then
			rises(me)
			fights(me)
			falls(me)
		end
		if v.ring then
			wait_until(function() return not world.is("piper.on") end)
			cuts = 0
			me:heal(99)
		end
	end
end
function on_hit(me, by, cost)
	if cost == 0 then return end
	cuts += 1
	me:sound("NA_SE_EN_STALKID_DAMAGE")
end
function on_beaten(me)
	me:sound("NA_SE_EN_STALKID_DEAD")
	me:begin("fall", 1.3)
	wait(0.8)
end
