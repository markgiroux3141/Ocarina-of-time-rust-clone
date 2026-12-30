-- a shell like the others that lie about, until Link is beside it. Then it has legs. Nothing gets through its claws; but it throws
-- itself at him, and off a shield it goes over on its back
local v = me.values
local soft, flipped = false, false
local function cry(name) me:sound(name) end
local function flat(p) return vector.create(p.x, 0, p.z) end
local function flip(me)
	flipped = true
	soft = true
	me:guard(false)
	cry("NA_SE_EN_TEKU_REVERSE")
	me:play("flip")
	local back = me:pos() - flat(link:pos() - me:pos()) / math.max(me:link_distance(), 1) * 60
	for i = 1, 8 do
		me:step_to(back, 160, 0)
		wait()
	end
	for i = 1, 46 do wait() end
	cry("NA_SE_EN_TEKU_JUMP_WATER")
	soft = false
	flipped = false
	me:guard(true)
	me:play("idle")
	wait(0.4)
end
function on_start(me)
	me:guard(true)
	me:lie_low(true)
	me:play("tuck")
	wait_until(function() return me:near_link(v.wakes or 88) or v.with and world.is(v.with) end)
	if v.with then wait(0.4) end
	me:set("on", true)
	cry("NA_SE_EN_TEKU_LAND_WATER")
	me:effect("dust", me:pos(), 1)
	me:play("idle")
	wait(0.45)
	me:lie_low(false)
	local cool = 10
	while true do
		local d = me:link_distance()
		cool -= 1
		if d > (v.leash or 420) then
			me:play("idle")
			wait(0.2)
		elseif d < 105 and cool <= 0 then
			me:begin("raise")
			cry("NA_SE_EN_SHELL_MOUTH")
			for _ = 1, 14 do
				me:step_to(link:pos(), 0, 170)
				wait()
			end
			me:begin("blow")
			cry("NA_SE_EN_TEKU_JUMP_WATER")
			local ahead = flat(link:pos() - me:pos())
			local there = me:pos() + ahead / math.max(vector.magnitude(ahead), 1) * 74
			local went = "missed"
			for _ = 1, 6 do
				me:step_to(there, 250, 0)
				went = me:strike(46, 44, 0.05, v.hurts or 0.5)
				if went ~= "missed" then break end
			end
			if went == "blocked" then
				flip(me)
			else
				soft = true
				me:guard(false)
				wait(0.8)
				soft = false
				me:guard(true)
			end
			cool = math.random(16, 34)
		else
			me:play("walk", d > 160 and 1.3 or 1)
			-- it comes at him from the side
			local side = flat(link:pos() - me:pos())
			local n = side / math.max(vector.magnitude(side), 1)
			local go = link:pos() + vector.create(-n.z, 0, n.x) * (d > 120 and 50 or 0)
			me:step_to(d > 70 and go or link:pos(), d > 70 and (v.speed or 74) or 0, 200)
			wait()
		end
	end
end
function on_hit(me, by, cost)
	if cost == 0 then
		if not soft then me:sound("NA_SE_IT_SHIELD_REFLECT_SW") end
		return
	end
	me:sound("NA_SE_EN_TEKU_DAMAGE")
end
function on_beaten(me)
	me:sound("NA_SE_EN_TEKU_DEAD")
	me:play("flip", 2)
	wait(0.7)
end
