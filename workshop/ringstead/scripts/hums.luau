-- What one hears at the well and at the empty grave: him, down there. Not once he's beaten
local PHRASE = { { "left", 0.6 }, { "right", 0.3 }, { "down", 0.9 }, { "left", 0.6 }, { "right", 0.3 }, { "down", 0.9 }, { "up", 0.6 }, { "left", 0.3 }, { "right", 0.9 }, { "left", 0.6 }, { "right", 0.3 }, { "down", 1.1 } }
function on_start(me)
	local v = me.values
	while not world.is("catacombs.piper.beaten") do
		if me:near_link(v.within or 260) then
			for _, n in PHRASE do
				me:note(n[1], v.within or 260, 0.97)
				wait(n[2])
			end
			me:note()
			wait(5)
		else
			wait(0.3)
		end
	end
end
