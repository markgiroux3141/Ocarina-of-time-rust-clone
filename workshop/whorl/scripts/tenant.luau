-- who lives here. Asleep until Link comes near; then it wants him out. Its hide turns everything: only when both its eyes are shut at
-- once does it sink down, and can be cut. Hurt once, it takes to the roof as well, and lets go over him.
-- What it's doing with itself is in its `count`, for its eyes and its body, which are things of their own:
-- 1 000 000 x (0 it lies, 1 its eyes are out, 2 it hangs and they're out, 3 it hangs, 4 it's sunk down, 5 it melts away) + 1000 x (how far it leans + 90) + its facing. As it melts, how far it has got, 0 to 100, instead of how far it leans
local v = me.values
local lean, state, hurt = 0, 0, 0
local TIGHT = 1700 * (1 + 1 / 2.6) / 2
local B = math.log(2.6) / (2 * math.pi)

local function flat(p) return vector.create(p.x, 0, p.z) end
local function ease(k) return k * k * (3 - 2 * k) end
local function tell(me)
	me:set("count", state * 1000000 + math.floor(lean + 90.5) * 1000 + math.floor(me:facing()) % 360)
end
local function pose(me, a, roll)
	lean = a
	me:tilt(a, roll or 0)
	tell(me)
end
-- the nearest spot to p where there's room for all of it
local function room(p, wide)
	local a = math.clamp(math.atan2(p.z, p.x), 0.30, 1.16)
	local mid = TIGHT * math.exp(-B * a)
	local r = math.clamp(vector.magnitude(flat(p)), mid - wide, mid + wide)
	return vector.create(math.cos(a) * r, me:pos().y, math.sin(a) * r)
end
local function blind()
	return world.get("eye_l.on") == 1 and world.get("eye_r.on") == 1
end
local function opens()
	world.set("eye_l.on", false)
	world.set("eye_r.on", false)
end
local function furious() return me:health() * 2 <= v.health end

-- both eyes shut: now
local function slump(me, seconds)
	me:sound("NA_SE_EN_DAIOCTA_MAHI")
	me:play("slump")
	hurt = 0
	state = 4
	local from, at = lean, me:pos()
	tell(me)
	wait(0.15) -- what stands for its bulk goes first: the two would push each other away
	me:lie_low(false)
	me:guard(false)
	for i = 1, math.floor(seconds * 20) do
		pose(me, from + (4 - from) * ease(math.min(i / 10, 1)) + 0.8 * math.sin(i * 0.3))
		me:put(at)
		if hurt >= 5 and i > 40 then break end
		wait()
	end
	me:guard(true)
	me:lie_low(true)
	me:sound("NA_SE_EN_DAIOCTA_VOICE")
	state = 1
	opens()
	me:play("idle")
	for i = 1, 14 do
		pose(me, 4 - 4 * i / 14)
		wait()
	end
end

local function slam(me)
	me:sound("NA_SE_EN_DAIOCTA_VOICE")
	me:play("idle")
	for i = 1, 20 do
		pose(me, -30 * ease(i / 20))
		me:step_to(link:pos(), 0, 44)
		if blind() then return end
		wait()
	end
	wait(furious() and 0.1 or 0.25)
	for i = 1, 5 do
		pose(me, -30 + 32 * (i / 5) ^ 2)
		wait()
	end
	world.shake(7, 0.6)
	me:sound("NA_SE_EN_DODO_K_COLI")
	local f = math.rad(me:facing())
	for i = -2, 2 do
		me:effect("dust", me:pos() + vector.create(math.sin(f + i * 0.5), 0, -math.cos(f + i * 0.5)) * 190, 3)
	end
	me:strike(250, 240, 0.2, 1, "knock")
	for i = 1, furious() and 14 or 24 do
		pose(me, 2 - 2 * i / 24)
		if blind() then return end
		wait()
	end
	pose(me, 0)
end

local function spit(me)
	me:play("idle")
	for shot = 1, furious() and 4 or 3 do
		me:sound("NA_SE_EN_OCTAROCK_FLOAT")
		for i = 1, shot == 1 and 14 or 8 do
			pose(me, -11 * ease(i / (shot == 1 and 14 or 8)))
			me:step_to(link:pos(), 0, 60)
			if blind() then return end
			wait()
		end
		me:sound("NA_SE_EN_NUTS_THROW")
		world.set("gob_t" .. (shot - 1) % 3 + 1 .. ".on", true)
		for i = 1, 5 do
			pose(me, -11 + 15 * i / 5)
			wait()
		end
	end
	for i = 1, 14 do
		pose(me, 4 - 4 * i / 14)
		if blind() then return end
		wait()
	end
end

-- up the wall and along the roof, where only its eyes show him where it is
local function climb(me)
	state = 0
	me:play("walk", 1.6)
	me:sound("NA_SE_EN_GOMA_CLIM")
	local low = me:pos().y
	local high = low + v.roof
	for i = 1, 44 do
		local k = ease(i / 44)
		me:put(vector.create(me:pos().x, low + (high - low) * k, me:pos().z))
		pose(me, 0, 180 * ease(math.clamp((i - 12) / 30, 0, 1)))
		if i % 6 == 0 then me:effect("dust", me:pos(), 2) end
		wait()
	end
	state = 2
	me:play("walk", 1.3)
	local fell = false
	for i = 1, furious() and 90 or 120 do
		local to = room(link:pos(), 170)
		me:step_to(vector.create(to.x, high, to.z), furious() and 170 or 130, 70)
		me:put(vector.create(me:pos().x, high, me:pos().z))
		pose(me, 0, 180)
		if i % 12 == 0 then me:effect("splash", vector.create(me:pos().x, low + 6, me:pos().z), 0.8) end
		if i % 30 == 0 then me:sound("NA_SE_EN_GOMA_WALK") end
		if blind() then
			fell = true
			break
		end
		wait()
	end
	state = fell and 2 or 3
	if fell then
		me:sound("NA_SE_EN_DAIOCTA_DAMAGE")
	else
		me:sound("NA_SE_EN_GOMA_CRY1")
		wait(0.5) -- the last moment to run
	end
	local p, fast, turned = me:pos(), 0, 180
	while p.y > low do
		fast += 2.6
		p = vector.create(p.x, math.max(low, p.y - fast), p.z)
		turned = math.max(0, turned - 14)
		me:put(p)
		pose(me, 0, turned)
		wait()
	end
	world.shake(9, 0.8)
	me:sound("NA_SE_EN_DODO_K_COLI2")
	for i = 0, 6 do
		me:effect("dust", p + vector.create(math.sin(i * 0.9), 0, math.cos(i * 0.9)) * 150, 3)
	end
	state = 0
	if turned > 0 then
		for i = 1, 8 do
			pose(me, 0, turned * (1 - i / 8))
			wait()
		end
	end
	pose(me, 0)
	if fell then
		slump(me, 6.5)
	else
		me:strike(170, 340, 0.15, 1, "knock")
		wait(0.9)
	end
	state = 1
end

function on_start(me)
	me:guard(true)
	me:lie_low(true)
	me:play("idle", 0.5)
	tell(me)
	wait_until(function() return me:near_link(v.wakes) end)
	me:set("on", true)
	-- the lid comes up behind him; then it opens its eyes
	local f = math.rad(me:facing())
	local way = vector.create(math.sin(f), 0, -math.cos(f))
	local side = vector.create(math.cos(f), 0, math.sin(f))
	world.watch(me:pos() + way * 330 + side * 90 + vector.create(0, 70, 0), me:pos() + way * 70 + vector.create(0, 110, 0), 4.6)
	wait(1.1)
	world.shake(3, 2)
	me:sound("NA_SE_EN_DAIOCTA_VOICE")
	world.music("boss")
	state = 1
	tell(me)
	for i = 1, 40 do
		pose(me, -9 * math.sin(i / 40 * math.pi))
		wait()
	end
	wait(1.2)
	local since, up = 0, false
	while true do
		if blind() then
			slump(me, 5.2)
			up = true
			since = 0
		end
		local d = me:link_distance()
		since += 1
		if up then
			up = false
			climb(me)
			since = 0
		elseif d < 275 and since > 12 then
			slam(me)
			since = furious() and 6 or 0
			-- too close too often, and it goes up without being hurt first
			if furious() and math.random(3) == 1 then up = true end
		elseif since > (furious() and 34 or 52) then
			spit(me)
			since = 0
		else
			me:play("walk", 1)
			me:step_to(room(link:pos(), 90), 0, 46)
			local to = room(link:pos(), 90)
			local left = vector.magnitude(flat(to - me:pos()))
			if left > 150 and d > 250 then me:step_to(to, furious() and 66 or 48, 40) end
			pose(me, 0)
			if since % 24 == 0 then me:sound("NA_SE_EN_DODO_M_MOVE") end
			wait()
		end
	end
end

function on_hit(me, by, cost)
	if cost == 0 then return end
	hurt += 1
	me:sound("NA_SE_EN_DAIOCTA_DAMAGE")
	for i = 1, 5 do
		me:scale(vector.create(0.02 * (1 + 0.03 * math.sin(i * 1.3)), 0.02 * (1 - 0.05 * math.sin(i * 1.3)), 0.02))
		wait()
	end
	me:scale(0.02)
end

function on_beaten(me)
	me:sound("NA_SE_EN_DAIOCTA_DEAD")
	world.set("eye_l.on", true)
	world.set("eye_r.on", true)
	state = 5
	local f = math.rad(me:facing())
	local way, side = vector.create(math.sin(f), 0, -math.cos(f)), vector.create(math.cos(f), 0, math.sin(f))
	world.watch(me:pos() + way * 420 + side * 260 + vector.create(0, 190, 0), me:pos() + vector.create(0, 60, 0), 5)
	world.shake(5, 3)
	me:play("walk", 1.5)
	-- what's wet in it goes back into the ground
	for i = 1, 84 do
		local k = ease(i / 84)
		me:scale(vector.create(0.02 * (1 + 0.16 * k), 0.02 * (1 - 0.93 * k), 0.02 * (1 + 0.1 * k)))
		me:set("count", state * 1000000 + math.floor(k * 100) * 1000 + math.floor(me:facing()) % 360)
		if i == 20 then world.music("boss_clear") end
		if i % 4 == 0 then
			me:effect("splash", me:pos() + vector.create(math.random(-150, 150), 20, math.random(-150, 150)), 2)
		end
		if i == 50 then me:sound("NA_SE_EN_DAIOCTA_DEAD2") end
		wait()
	end
end
