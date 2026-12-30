-- all of the falls: as much of them as `by` has counted, to 1000. `thin`: how wide what comes down anyway is
function on_start(me)
	local v = me.values
	local before = -1
	while true do
		local k = math.min(1, (world.get(v.by .. ".count") or 0) / 1000)
		if k ~= before then
			before = k
			me:show(k > 0)
			me:fade(math.min(1, k * 2.5))
			me:scale(vector.create(v.thin + (1 - v.thin) * k, 1, 1))
		end
		wait()
	end
end
