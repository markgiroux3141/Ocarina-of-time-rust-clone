-- how the knot looks, and how it comes loose
function on_start(me)
	local home, t = me:home(), me.values.of * 2
	local fact = ("knot_%d.on"):format(me.values.of)
	while world.get(fact) == 0 do
		t += 0.05
		local k = 1 + math.sin(t * 2) * 0.012
		me:scale(vector.create(k, k, k))
		wait()
	end
	for i = 1, 16 do
		me:scale(vector.create(1 - i * 0.03, 1 - i * 0.06, 1 - i * 0.03))
		me:put(home - vector.create(0, i * i * 0.45, 0))
		wait()
	end
	me:remove()
end
