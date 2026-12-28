-- out of the black water as Link passes
function on_start(me)
	local home, up, t, was = me:home(), 0, math.random() * 6, false
	while true do
		local l = link:pos()
		local far = vector.magnitude(vector.create(l.x - home.x, 0, l.z - home.z))
		if far > 900 then
			wait(0.5)
		else
			local near = far < 135
			if near and not was then
				wait(math.random() * 0.5)
				me:effect("splash", home + vector.create(0, 96, 0), 0.5)
				me:sound("NA_SE_EN_DEADHAND_HAND_AT")
			end
			was = near
			up += ((near and 1 or 0) - up) * (near and 0.22 or 0.05)
			t += 0.2
			me:show(up > 0.02)
			me:put(home + vector.create(0, me.values.up * up, 0))
			me:tilt(math.sin(t * 0.7) * 7, me.values.lean * 14 * up + math.sin(t) * 6)
			if far < 34 and l.y < home.y + 100 then link:hurt(0.25) end
			wait()
		end
	end
end
