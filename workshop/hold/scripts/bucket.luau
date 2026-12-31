-- Round and round on the rope. `track`: a line that ends where it began; `first`: how much of the round it's ahead
local v = me.values
local P, L = {}, { 0 }
for j, p in v.track do
	P[j] = vector.create(p[1], p[2], p[3])
	if j > 1 then L[j] = L[j - 1] + vector.magnitude(P[j] - P[j - 1]) end
end

function on_start(me)
	local all = L[#L]
	local s, j = v.first * all, 2
	while true do
		if s >= all then s, j = s - all, 2 end
		while j < #L and L[j] < s do j += 1 end
		me:put(P[j - 1] + (P[j] - P[j - 1]) * ((s - L[j - 1]) / math.max(L[j] - L[j - 1], 0.001)))
		wait()
		s += v.pace / 20
	end
end
