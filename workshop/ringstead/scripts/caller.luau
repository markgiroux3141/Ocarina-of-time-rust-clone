-- Osric, up over the gate, for as long as the bridge is up. He calls down to whoever is on the road; then the bridge knows it may come down (his fact `on`)
function on_start(me)
	local v = me.values
	local function at(z0, z1, x)
		local p = link:pos()
		return p.z > z0 and p.z < z1 and math.abs(p.x - (v.middle or 0)) < x
	end
	me:play("idle")
	local out, within
	wait_until(function()
		out, within = at(v.road - 140, v.road + 260, 260), at(v.gate - 330, v.gate - 60, 130)
		return out or within
	end)
	wait(0.3)
	if out then
		world.watch(me:pos() + vector.create(-70, 34, 170), me:pos() + vector.create(0, 34, 0), 3.5)
		wait(0.8)
	end
	me:play("talk")
	me:say(if out then v.calls else v.inside)
	me:play("idle")
	me:set("on", true)
end
