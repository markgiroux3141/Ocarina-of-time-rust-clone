-- A shut door with somebody behind it
local v = me.values
local n = 0

function on_start(me)
	me:button("check")
end

function on_talk(me)
	world.sound("NA_SE_PL_KNOCK")
	wait(0.5)
	n = math.min(n + 1, 2)
	if n == 1 then
		me:say(v.says)
	end
	local i = me:ask(v.asks, v.answers)
	me:say(v.replies[i])
end
