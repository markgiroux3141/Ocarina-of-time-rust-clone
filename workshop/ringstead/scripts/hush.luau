-- The tune, played to its end: whoever is still on their feet down here may lie down
function on_start(me)
	wait_until(function() return world.is("piper.beaten") end)
	-- whoever wants to go without having learnt it finds that he can't
	wait_until(function() return world.is("has zeldas_lullaby") or link:pos().z > me:pos().z + 40 and link:pos().z < me:pos().z + 150 and world.is("holder_1.on") end)
	if not world.is("has zeldas_lullaby") then
		me:say("They won't let go of it.\n\nThey aren't angry. They're waiting\nfor something.\n\nThere was writing on her tomb.")
	end
end
function on_song(me, song)
	if song ~= "lullaby" or me:get("on") == 1 or not world.is("piper.beaten") then return end
	local v = me.values
	wait(0.3)
	local p = function(n) return vector.create(v[n .. "x"], v[n .. "y"], v[n .. "z"]) end
	world.watch(p("e"), p("l"), 4.6)
	wait(1.1)
	me:set("on", true)
	wait(2)
	world.sound("NA_SE_SY_CORRECT_CHIME")
end
