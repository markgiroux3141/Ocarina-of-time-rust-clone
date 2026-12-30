-- The Piper. He plays for eight seconds (`on`), and whoever lies about gets up; then he's out of breath, and they fall down again.
-- Alone he does it on the old queen's tomb. When Link comes for him he goes from one of the kings' tombs to another, and leaps away from
-- whoever comes near while he plays. Out of breath he comes down off it, and can be reached; a seed from the slingshot takes his breath
-- away early. The tune stops one note short of its end, always. He doesn't know there is one more.
-- `count`: which phrase it is, for the ring of the dead; 100 more once he's half beaten
local v = me.values
local PHRASE = { { "left", 0.6 }, { "right", 0.3 }, { "down", 0.9 }, { "left", 0.6 }, { "right", 0.3 }, { "down", 0.9 }, { "up", 0.6 }, { "left", 0.3 }, { "right", 0.9 }, { "left", 0.6 }, { "right", 0.3 }, { "down", 1.1 } }
local at, left, bend, pace, over = 0, 0, 1, 1, true
local knocked, cuts, spot = false, 0, 0
local function flat(p) return vector.create(p.x, 0, p.z) end
local function furious(me) return me:health() * 2 <= v.health end
local function begins(me)
	at, left, over, knocked = 0, 0, false, false
	pace, bend = furious(me) and 1.12 or 1, furious(me) and 1.03 or 1
	me:set("on", true)
end
local function breath(me)
	over = true
	me:note()
	me:set("on", false)
end
-- an update of the tune, whatever else he's doing. In a rage he goes round again before he stops
local function goes_on(me)
	if over then return end
	left -= 0.05 * pace
	if left > 0 then return end
	at += 1
	local n = PHRASE[furious(me) and (at - 1) % #PHRASE + 1 or at]
	if not n or furious(me) and at > 18 then return breath(me) end
	left += n[2]
	me:note(n[1], 2600, bend)
end
local function tomb(i) return vector.create(v["x" .. i], v.tomb, v["z" .. i]) end
local function leap(me, to, frames)
	local from = me:pos()
	me:guard(true)
	me:sound("NA_SE_EN_STAL_JUMP")
	me:play("walk", 1.2)
	for i = 1, frames do
		local k = i / frames
		me:put(from + (to - from) * k + vector.create(0, 74 * 4 * k * (1 - k), 0))
		me:step_to(link:pos(), 0, 260)
		goes_on(me)
		wait()
	end
	me:put(to)
	me:guard(false)
	me:sound("NA_SE_EN_STALKID_WALK")
	me:effect("dust", to, 0.6)
end
local function another(me)
	local best, far = 1, -1
	for i = 1, 6 do
		local d = vector.magnitude(flat(tomb(i) - link:pos())) + math.random(0, 140)
		if i ~= spot and d > far then best, far = i, d end
	end
	spot = best
	leap(me, tomb(best), 15)
end
-- down on the floor beside his tomb, on the side where Link is
local function down(me)
	local p = me:pos()
	local r = flat(p) - vector.create(v.cx, 0, v.cz)
	r = r / math.max(vector.magnitude(r), 1)
	local side = vector.create(-r.z, 0, r.x)
	local l = flat(link:pos() - p)
	if vector.dot(side, l) < 0 then side = -side end
	leap(me, vector.create(p.x, v.floor, p.z) + side * 54, 9)
end
local function fight(me)
	local n = 0
	while true do
		n += 1
		me:set("count", n + (furious(me) and 100 or 0))
		begins(me)
		another(me)
		local rest = 24
		while not over and not knocked do
			me:play("idle", pace)
			me:step_to(link:pos(), 0, 140)
			goes_on(me)
			rest -= 1
			if rest <= 0 and vector.magnitude(flat(link:pos() - me:pos())) < 92 then
				another(me)
				rest = 24
			end
			wait()
		end
		local hit = knocked
		breath(me)
		cuts = 0
		if hit then
			me:sound("NA_SE_EN_STALWALL_DEAD")
			me:play_once("struck")
		end
		down(me)
		me:play("gasp")
		me:sound("NA_SE_VO_ST_DAMAGE")
		for i = 1, math.floor(20 * ((furious(me) and 3.6 or 4.8) + (hit and 0.8 or 0))) do
			if cuts >= 3 then break end
			if i % 30 == 0 then me:sound("NA_SE_VO_LI_GROAN") end
			wait()
		end
		if me:link_distance() < 74 then
			me:begin("raise")
			for _ = 1, 11 do
				me:step_to(link:pos(), 0, 240)
				wait()
			end
			me:begin("blow")
			me:sound("NA_SE_EN_STALKID_ATTACK")
			me:strike(58, 46, 0.2, v.hurts, "knock")
			wait(0.3)
		end
	end
end
function on_start(me)
	local far = me:home()
	local function near() return vector.magnitude(flat(link:pos() - far)) < v.wakes and link:pos().y < v.top end
	breath(me)
	me:lie_low(true)
	local rest = 1.5
	while not near() do
		me:play("gasp", 0.8)
		for _ = 1, rest * 20 do
			if near() then break end
			wait()
		end
		if near() then break end
		rest = 5
		begins(me)
		while not over and not near() do
			me:play("idle")
			goes_on(me)
			wait()
		end
		breath(me)
	end
	breath(me)
	-- he hasn't had anybody listen for a long time
	world.music("none")
	local l = flat(link:pos() - far)
	l = l / math.max(vector.magnitude(l), 1)
	local side = vector.create(-l.z, 0, l.x)
	me:play("gasp", 0.5)
	world.watch(far + l * 118 + side * 40 + vector.create(0, 34, 0), far + vector.create(0, 58, 0), 3.4)
	wait(0.9)
	me:play("idle", 0.4)
	for _ = 1, 16 do
		me:step_to(link:pos(), 0, 300)
		wait()
	end
	me:sound("NA_SE_EN_STALWALL_LAUGH")
	wait(1.4)
	me:lie_low(false)
	fight(me)
end
function on_hit(me, by, cost)
	if cost == 0 then return end
	me:sound("NA_SE_EN_STAL_DAMAGE")
	if over then cuts += 1 else knocked = true end
end
function on_beaten(me)
	breath(me)
	me:lie_low(true)
	me:sound("NA_SE_EN_STAL_DEAD")
	local f = math.rad(me:facing())
	local way, side = vector.create(math.sin(f), 0, -math.cos(f)), vector.create(math.cos(f), 0, math.sin(f))
	world.watch(me:pos() + way * 120 + side * 44 + vector.create(0, 62, 0), me:pos() + vector.create(0, 34, 0), 3)
	me:play_once("die")
	wait(0.7)
	me:say("I only ever had it through the window.\n\nShe always stopped, once they were\nasleep.\n\nIs there more of it?")
	me:give("fairy_ocarina")
end
