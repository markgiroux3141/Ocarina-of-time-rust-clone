-- one of the two hands over the host's belly
function on_start(me)
	local home, v = me:home(), me.values
	wait_until(function() return world.get("host_head.count") == 2 or link:pos().z > home.z end)
	wait(0.7)
	me:sound("NA_SE_EN_DEADHAND_HAND_AT")
	me:go_to(home + vector.create(v.by, 6, -16), 74)
end
