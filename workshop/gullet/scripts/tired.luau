-- he goes down with what he holds
function on_start(me)
	local home, top = me:home(), nil
	while true do
		local s = world.where("slab")
		if s then
			top = top or s.y
			me:put(home + vector.create(0, s.y - top + (top - s.y > 1 and math.random() * 1.2 or 0), 0))
		end
		wait()
	end
end
