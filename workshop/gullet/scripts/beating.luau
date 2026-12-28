-- a heart, or something that thinks it is one. Faster the nearer Link is
function on_start(me)
	wait(me.values.late)
	while true do
		local d = me:link_distance()
		if d > 900 then
			wait(1)
		else
			for _, k in { 1.05, 1.13, 1.16, 1.08, 1.02, 1.07, 1.09, 1.03, 1 } do
				me:scale(vector.create(k, 2 - k * 0.98, k))
				wait()
			end
			wait(math.clamp(d / 420, 0.1, 1.2))
		end
	end
end
