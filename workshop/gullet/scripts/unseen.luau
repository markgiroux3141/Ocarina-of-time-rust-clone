-- it only moves while nobody looks at it
local function seen(me)
	local d = me:pos() - link:pos()
	local want = math.deg(math.atan2(d.x, -d.z))
	return math.abs((want - link:facing() + 540) % 360 - 180) < 78
end
function on_start(me)
	local v = me.values
	me:face(me:facing())
	while true do
		wait(0.45)
		local l = link:pos()
		if l.z > v.low and l.z < v.high and not seen(me) then
			local d = l - me:pos()
			local flat = vector.create(d.x, 0, d.z)
			local far = vector.magnitude(flat)
			me:face(l)
			if far > 62 then
				me:put(me:pos() + flat * (math.min(v.step, far - 56) / far))
				me:sound("NA_SE_EN_DEADHAND_WALK")
			else
				-- it's there
				me:play_once("object_rd/gGibdoRedeadLookBackAnim")
				me:play("object_rd/gGibdoRedeadIdleAnim")
				if me:near_link(75) and not seen(me) then
					me:sound("NA_SE_EN_REDEAD_CRY")
					world.shake(5, 0.6)
					link:hurt(0.5)
					wait(1)
					me:put(me:home())
					wait(4)
				end
			end
		end
	end
end
