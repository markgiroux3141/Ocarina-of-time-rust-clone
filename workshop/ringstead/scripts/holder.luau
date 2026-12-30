-- One of the two who hang on the gate, on the crypt's side of it. In the Piper's pauses they lie down; when he's gone for good they
-- hold it only against somebody who wants to get out, and until the tune has been played to its end. `on`: it has hold of the bars
local v = me.values
local function up()
	if world.is("hush.on") then return false end
	return world.is("piper.on") or world.is("piper.beaten") and link:pos().z > v.inside
end
function on_start(me)
	me:set("on", false)
	me:play("heap")
	while true do
		wait_until(up)
		wait(v.late or 0)
		me:sound("NA_SE_EN_STALKID_WALK")
		me:begin("rise", 1.3)
		wait(1.1)
		if up() then
			me:set("on", true)
			while up() do
				me:play(world.get("gate.count") > 22 and "haul" or "hold")
				wait()
			end
			me:set("on", false)
		end
		me:sound("NA_SE_EN_STAL_DEAD")
		me:begin("fall")
		wait(0.8)
		me:play("heap")
	end
end
