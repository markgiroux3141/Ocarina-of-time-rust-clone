-- Up and down the column, from the lowest gallery to its top, stopping at each. One starts at the bottom, its twin at the top.
function on_start(me)
	local v = me.values
	local home = me:home()
	local at, way = v.first, v.first > 1 and -1 or 1
	while true do
		wait(v.rests)
		at += way
		me:go_to(vector.create(home.x, v.low + v.storey * (at - 1), home.z), v.pace)
		if at >= 5 then way = -1 elseif at <= 1 then way = 1 end
	end
end
