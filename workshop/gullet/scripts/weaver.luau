-- up on the ceiling. She can't see. She feels where nothing moves
function on_start(me)
	local home, v = me:home(), me.values
	local at, still, was, turn = home, 0, link:pos(), 0
	while true do
		local l = link:pos()
		if l.z < v.low - 40 or l.z > v.high + 40 then
			still = 0
			was = l
			wait(0.3)
		else
			local moved = vector.magnitude(vector.create(l.x - was.x, 0, l.z - was.z))
			was = l
			still = moved < 1 and still + 0.05 or 0
			local d = vector.create(math.clamp(l.x, -v.wide, v.wide) - at.x, 0, math.clamp(l.z, v.low, v.high) - at.z)
			local far = vector.magnitude(d)
			local fast = still > 0.6 and 13 or 4.2
			if far > 6 then
				at += d * (math.min(fast, far) / far)
				local want = math.deg(math.atan2(d.x, -d.z))
				turn += math.clamp((want - turn + 540) % 360 - 180, -6, 6)
				if math.random() < 0.10 then me:sound("NA_SE_EN_STALTU_ROLL") end
			end
			me:put(at)
			me:face(turn)
			me:tilt(math.random(-1, 1), math.random(-2, 2))
			if still > 1.5 and far < 70 then
				me:sound("NA_SE_EN_STALTU_LAUGH")
				wait(0.45)
				local by = 0
				while by < v.drop do
					by = math.min(by + 26, v.drop)
					me:put(at - vector.create(0, by, 0))
					local h = link:pos() - at
					if by > v.drop - 60 and math.abs(h.x) < 75 and math.abs(h.z) < 95 then link:hurt(1.5) end
					wait()
				end
				me:sound("NA_SE_EN_REDEAD_ATTACK")
				world.shake(5, 0.4)
				for i = 1, 14 do
					me:put(at - vector.create(0, by + math.sin(i) * 5, 0))
					me:face(turn + math.sin(i * 1.9) * 14)
					wait()
				end
				while by > 0 do
					by = math.max(by - 7, 0)
					me:put(at - vector.create(0, by, 0))
					wait()
				end
				still = 0
				was = link:pos()
				wait(0.6)
			end
			wait()
		end
	end
end
