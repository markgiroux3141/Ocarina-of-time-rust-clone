-- up past the great one. It stops at the face. `count`: 0 below, 1 on the way, 2 at the face, 3 let go, 4 above
function on_start(me)
	local home, v = me:home(), me.values
	local function up(by) return home + vector.create(0, by, 0) end
	while true do
		me:set("count", 0)
		wait_until(function() return me:link_on() end)
		wait(1)
		me:sound("NA_SE_EV_CHAIN_KEY_UNLOCK")
		me:set("count", 1)
		me:go_to(up(v.face), 85)
		me:sound("NA_SE_EV_STONEDOOR_STOP")
		world.shake(3, 0.5)
		me:set("count", 2)
		-- face to face, over his shoulder
		world.watch(me:pos() + vector.create(52, 104, -112), vector.create(v.tx, v.ty, v.tz), 4.5)
		wait(5.5)
		me:set("count", 3)
		me:go_to(up(v.top), 130)
		me:sound("NA_SE_EV_STONEDOOR_STOP")
		me:set("count", 4)
		wait_until(function() return link:pos().y < home.y + 100 end)
		me:go_to(home, 200)
	end
end
