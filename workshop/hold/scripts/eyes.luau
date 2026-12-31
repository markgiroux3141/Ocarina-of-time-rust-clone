-- What burns in the Grin's eyes: low, until Link has come over the ridge and it can be seen; then whoever sits up there stirs it.
-- `wakes`: how far north he has to be; `low`: how much of it there is before; `fades`: it's light and not fire; `sound`: what's heard
local v = me.values

local function much(me, k)
	if v.fades then
		me:fade(k)
	else
		me:scale(k)
	end
end

function on_start(me)
	if link:pos().z >= v.wakes then
		much(me, v.low)
		wait_until(function() return link:pos().z < v.wakes end)
		wait(0.6)
		if v.sound then
			world.sound(v.sound)
			world.shake(2, 0.5)
		end
		for i = 1, 26 do
			local t = i / 26
			-- it leaps up, and settles
			much(me, v.low + (1 - v.low) * (t + (v.fades and 0 or 0.45 * math.sin(math.pi * t))))
			wait()
		end
	end
	much(me, 1)
end
