-- half of what grew over the way out
function on_start(me)
	wait_until(function() return world.get("last_heart.on") == 1 end)
	wait(2.2)
	me:sound("NA_SE_EN_DEADHAND_HAND_AT")
	me:go_to(me:home() + vector.create(me.values.by, 0, 0), 30)
end
