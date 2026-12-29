-- larger and smaller: something that's alive. much: how much; time: of one breath
function on_start(me)
	local t = 0
	while true do
		t = t + 0.05
		local b = math.sin(t * 6.2832 / (me.values.time or 3))
		local k = (me.values.much or 0.06) * (b + 0.35 * math.max(0, math.sin(t * 12.566 / (me.values.time or 3) + 1)))
		me:scale(vector.create(1 + k * 0.7, 1 + k, 1 + k * 0.7))
		wait()
	end
end
