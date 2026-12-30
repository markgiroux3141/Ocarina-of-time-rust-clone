-- Behind the barred door: somebody goes up and down, eleven steps and a turn. He hasn't slept since the harvest.
-- Whoever plays the tune at his door: he stops to listen, and then he sits down. `on`: he's asleep. The door stays shut
local heard = false
function on_start(me)
	local n = 0
	while me:get("on") ~= 1 do
		if heard then
			wait(1.6)
			for _ = 1, 3 do
				me:sound("NA_SE_PL_WALK_CONCRETE")
				wait(1.1)
			end
			me:sound("NA_SE_EV_WOOD_BOUND")
			wait(1.5)
			me:set("on", true)
			me:say("Behind the door somebody sits down.\n\nThen there is breathing, slow, as of\nsomebody who has a lot of it to\ncatch up on.")
			return
		end
		if me:near_link(330) then
			n += 1
			me:sound("NA_SE_PL_WALK_CONCRETE")
			wait(n % 11 == 0 and 1.7 or 0.62)
		else
			wait(0.3)
		end
	end
end
function on_song(me, song)
	if song == "lullaby" and me:near_link(260) then heard = true end
end
