-- a length of the long bridge, while that still moves. The far end is fast; the near end is where the ropes have hauled it (by: whose `count` says how far, of 1000);
-- between them it hangs as low as the length of its deck lets it. at: where on the bridge this piece is, wide: how much of it that is, both from 0 to 1
function on_start(me)
	local v = me.values
	local near, out = me:home(), vector.create(v.ex, 0, v.ez)
	local n = 0
	while not (world.is(v.opens) and world.get(v.by .. ".on") == 1) do
		local s = (world.get(v.by .. ".count") or 0) / 1000
		local from, y0 = v.out * (1 - s), -v.down * (1 - s)
		local l, up = v.l - from, v.up - y0
		local d = math.sqrt(l * l + up * up)
		local sag = l * math.sqrt(math.max(0, v.long / d - 1) * 0.375) * (d / l) * (d / l)
		n += 1
		sag += 5 * math.sin(n * 0.045) * math.max(0, 1 - s * 1.1)
		local h = function(u) return y0 + up * u - 4 * sag * u * (1 - u) end
		local a, b = math.max(0, v.at - v.wide / 2), math.min(1, v.at + v.wide / 2)
		me:put(near + out * (from + l * v.at) + vector.create(0, (h(a) + h(b)) / 2, 0))
		me:tilt(-math.deg(math.atan2(h(b) - h(a), l * (b - a))), 0)
		wait()
	end
	wait()
	me:remove()
end
