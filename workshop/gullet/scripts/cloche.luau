-- the lid Link is served under. It's lifted once, for the guests
function on_start(me)
	local home = me:home()
	if me:link_distance() > 100 then
		me:remove()
		return
	end
	-- from inside: dark, and somebody taps on it
	world.watch(home + vector.create(34, 52, -84), home + vector.create(-6, 40, 60), 6.4)
	wait(0.8)
	for i = 1, 3 do
		me:sound("NA_SE_EV_METALDOOR_CLOSE")
		world.shake(2, 0.2)
		wait(0.65)
	end
	wait(0.6)
	me:sound("NA_SE_EV_CHAIN_KEY_UNLOCK")
	world.sound("NA_SE_EN_GANON_BREATH")
	local by, fast = 0, 0
	while by < 640 do
		fast = math.min(fast + 0.35, 14)
		by += fast
		me:put(home + vector.create(0, by, 0))
		me:tilt(math.min(by * 0.04, 9), 0)
		wait()
	end
	me:remove()
end
