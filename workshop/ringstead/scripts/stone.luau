-- The old queen's stone, with her tune cut in it. Whoever takes out an ocarina before it can learn it: the whole of it
local v = me.values
function on_start(me)
	me:button("check")
	wait_until(function() return world.is("piper.beaten") end)
	if world.is("has zeldas_lullaby") then return end
	wait_until(function() return world.is("has fairy_ocarina") end)
	me:teach(v.song, v.near)
end
function on_talk(me)
	if world.is("piper.beaten and not has fairy_ocarina") then
		me:give("fairy_ocarina")
	end
	if world.is("piper.beaten and not has zeldas_lullaby") then
		me:say("SHE PLAYED THEM TO SLEEP\n\nUnder that there are seven signs,\nand somebody has worn the last one\nsmooth with their thumb.\n\n(Take out your ocarina here.)")
	else
		me:say("SHE PLAYED THEM TO SLEEP\n\nUnder that there are seven signs,\nand somebody has worn the last one\nsmooth with their thumb.")
	end
end
