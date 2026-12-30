-- what clouds the water: it goes as `by` counts from 1000 to 2000
function on_start(me)
	local v = me.values
	while true do
		local k = math.clamp(((world.get(v.by .. ".count") or 0) - 1000) / 1000, 0, 1)
		me:fade(1 - k)
		me:show(k < 1)
		if k >= 1 then return end
		wait()
	end
end
