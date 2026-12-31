-- What a chain hangs on. Three good blows and it's off the wall
local hits, busy = 0, false

function on_start(me)
	if world.get(me.values.pet .. ".on") == 1 then me:remove() return end
	me:body(-40, 20) -- a child's sword doesn't come up to it
end

function on_hit(me)
	if busy then return end
	busy = true
	hits += 1
	me:sound("NA_SE_IT_HAMMER_HIT")
	me:effect("sparks", me:pos(), 0.5)
	local home = me:home()
	for i = 1, 5 do
		me:tilt(0, hits * 7 + (i % 2 == 0 and 5 or -5))
		wait()
	end
	me:tilt(0, hits * 7)
	if hits < 3 then
		wait(0.15)
		busy = false
		return
	end
	me:sound("NA_SE_EV_WALL_BROKEN")
	me:effect("dust", home)
	world.set(me.values.pet .. ".on", true)
	for i = 1, 8 do
		me:put(home + vector.create(0, -0.75 * i * i, 0))
		me:tilt(0, 21 + 11 * i)
		wait()
	end
	world.sound("NA_SE_SY_CORRECT_CHIME")
	me:remove()
end
