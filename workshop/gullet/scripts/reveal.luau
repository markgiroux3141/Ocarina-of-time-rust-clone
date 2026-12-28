-- shows what Link has walked into, once
function on_start(me)
	local v = me.values
	wait_until(function()
		local l = link:pos()
		return l.z > me:home().z and l.z < me:home().z + 300 and math.abs(l.y - v.low) < 80
	end)
	world.watch(vector.create(v.fx, v.fy, v.fz), vector.create(v.tx, v.ty, v.tz), v.long)
	wait(0.8)
	me:sound("NA_SE_EN_GANON_BREATH")
	world.shake(2, 1.5)
end
