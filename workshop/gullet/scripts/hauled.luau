-- somebody pulls it up, hand over hand, once Link stands on it
function on_start(me)
	local home, v = me:home(), me.values
	while true do
		wait_until(function() return me:link_on() end)
		wait(0.6)
		me:sound("NA_SE_EN_MGANON_UNARI")
		for i = 1, 4 do
			me:go_to(home + vector.create(0, v.up * i / 4, 0), v.fast)
			me:sound("NA_SE_EV_CHAIN_KEY_UNLOCK")
			wait(0.35)
		end
		wait_until(function() return not me:link_on() end)
		wait(2.5)
		me:go_to(home, v.fast * 1.4)
	end
end
