-- the same heart, afterwards
function on_start(me)
	me:show(false)
	wait_until(function() return world.get("last_heart.on") == 1 end)
	me:show(true)
	for i = 1, 60 do
		me:scale(vector.create(1 - i * 0.002, 1 - i * 0.004, 1 - i * 0.002))
		wait()
	end
end
