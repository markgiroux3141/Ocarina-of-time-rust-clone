-- where it's going to come down
function on_start(me)
	me:show(false)
	while true do
		local p = world.where("tenant")
		if not p then me:remove() return end
		local up = p.y - me:home().y
		me:show(up > 20)
		if up > 20 then
			me:put(vector.create(p.x, me:home().y, p.z))
			me:scale(math.clamp(1.15 - up / 900, 0.5, 1.15))
		end
		wait()
	end
end
