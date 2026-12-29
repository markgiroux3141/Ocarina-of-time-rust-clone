-- to and fro: a pendulum, a cradle, a sign in the wind. far: degrees; time: of one swing there and back; way: "side" or "front"; struck: only after something hit it, less and less; by: the thing beside it that's hit in its place, when it hangs from too high up (struck.luau)
local a, t = 0, 0
local function lean(me, x) if me.values.way == "front" then me:tilt(x, 0) else me:tilt(0, x) end end
function on_start(me)
	local far, time = me.values.far or 8, me.values.time or 2
	if not me.values.struck then a = far end
	local by = me.values.by
	local last = by and world.get(by .. ".count") or 0
	while true do
		t = t + 0.05
		if by then
			local n = world.get(by .. ".count") or 0
			if n ~= last then last, a, t = n, far, 0 end
		end
		if me.values.struck then a = a * 0.985 end
		if me.values.near and me:near_link(me.values.near) then a = math.max(a, far * 0.6) end
		lean(me, a * math.sin(t * 6.2832 / time))
		wait()
	end
end
function on_hit(me)
	if not me.values.struck then return end
	if me.values.sound then me:sound(me.values.sound) end
	a, t = me.values.far or 8, 0
end
