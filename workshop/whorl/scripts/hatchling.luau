-- in its egg until somebody runs past, or strikes near it. It sees badly and bites well
local v = me.values
local function flat(p) return vector.create(p.x, 0, p.z) end
function on_start(me)
	me:lie_low(true)
	me:show(false)
	local home, last, loud = me:home(), link:pos(), 0
	while true do
		local p = link:pos()
		local fast = vector.magnitude(flat(p - last))
		last = p
		-- a few steps of running, not one
		loud = math.max(0, loud + (vector.magnitude(flat(p - home)) < (v.hears or 135) and fast > (v.loud or 4.6) and 1 or -0.5))
		if loud > 5 then break end
		wait()
	end
	wait((v.late or 0))
	me:put(home)
	me:sound("NA_SE_EN_GOMA_BJR_EGG2")
	me:effect("dust", home + vector.create(0, 20, 0), 0.8)
	me:show(true)
	me:begin("raise")
	local d = flat(link:pos() - home)
	local to = home + d / math.max(vector.magnitude(d), 1) * 56
	for i = 1, 9 do -- out of the shell in one hop
		me:step_to(to, 124, 400)
		wait()
	end
	me:lie_low(false)
	local cool = 0
	while true do
		local d = me:link_distance()
		cool -= 1
		if d < 44 and cool <= 0 then
			me:begin("raise", 1.4)
			wait(0.3)
			me:begin("blow", 1.4)
			me:sound("NA_SE_EN_GOMA_BJR_CRY")
			me:strike(34, 30, 0.15, v.hurts or 0.25)
			wait(0.6)
			cool = 14
		elseif d < 420 then
			me:play("walk", 1.2)
			me:step_to(link:pos(), v.speed or 66, 190)
			wait()
		else
			me:play("idle")
			wait(0.2)
		end
	end
end
function on_hit(me) me:sound("NA_SE_EN_GOMA_BJR_DAM1") end
function on_beaten(me)
	me:sound("NA_SE_EN_GOMA_BJR_DEAD")
	for i = 1, 8 do
		me:tilt(0, i * 22)
		wait()
	end
end
