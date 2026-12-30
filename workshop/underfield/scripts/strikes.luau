-- The house wakes: the rest of the twelve strokes, and what each of them does. count: which storey it's got to
-- One stroke, 0.8 seconds of it. The bell is one of the sounds that never end: with world.sound it would strike every two seconds for good
local function strike(me)
	world.shake(2, 0.3)
	for i = 1, 16 do
		me:hum("NA_SE_EV_SHIP_BELL")
		wait()
	end
end
local p = vector.create
-- it's heard from close by the eye, so it's as loud on every storey
local function look(me, from, to, seconds)
	me:put(from + (to - from) * 0.1)
	world.watch(from, to, seconds)
end

function on_start(me)
	if world.is("woken") then
		return
	end
	world.set("struck", 1)
	me:set("count", 0)
	-- the hall, with every candle lit
	look(me, p(150, 60, 196), p(-30, 250, -90), 3.6)
	wait(0.7)
	strike(me)
	wait(0.6)
	strike(me)
	wait(0.6)
	-- Nod, and a bed with a blue blanket
	look(me, p(-352, 330, 104), p(-280, 244, -10), 5)
	me:set("count", 1)
	wait(0.6)
	strike(me)
	wait(1.2)
	strike(me)
	wait(1.2)
	-- a door that has been shut
	look(me, p(-400, 300, 200), p(-476, 268, 128), 4.6)
	me:set("count", 2)
	wait(0.6)
	strike(me)
	wait(1.0)
	strike(me)
	wait(1.0)
	-- and in the cellar somebody stops listening
	look(me, p(-20, -146, 10), p(-96, -153, -78), 2.4)
	me:set("count", 3)
	wait(0.5)
	strike(me)
	wait(0.9)
	look(me, p(-10, -130, 100), p(-44, -158, -30), 4.4)
	me:set("count", 4)
	wait(0.9)
	strike(me)
	wait(2.2)
	-- twelve
	look(me, p(20, 320, 70), p(0, 338, -75), 2.8)
	wait(0.6)
	strike(me)
	wait(1.4)
	world.sound("NA_SE_SY_CORRECT_CHIME")
	me:set("count", 5)
	world.set("woken", 1)
end
