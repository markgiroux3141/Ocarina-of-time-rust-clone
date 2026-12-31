-- A hammer as heavy as a house: up slowly, down all at once
function on_start(me)
	local v = me.values
	local low = me:home()
	local high = low + vector.create(0, v.lift, 0)
	wait(v.late)
	while true do
		me:go_to(high, 95)
		wait(0.3)
		me:go_to(low, 1100)
		if me:near_link(1100) then
			me:sound("NA_SE_IT_HAMMER_HIT")
			me:effect("dust", low + vector.create(0, 6, 0), 0.4)
		end
		wait(v.rests)
	end
end
