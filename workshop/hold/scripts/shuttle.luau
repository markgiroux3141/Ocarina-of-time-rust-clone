-- A bucket on a cable: there, a while to be emptied, and back
function on_start(me)
	local v = me.values
	local home, far = me:home(), vector.create(me.values.ex, me.values.ey, me.values.ez)
	while true do
		me:go_to(far, v.pace)
		wait(5)
		me:go_to(home, v.pace)
		wait(5)
	end
end
