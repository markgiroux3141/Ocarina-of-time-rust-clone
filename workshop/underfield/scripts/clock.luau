-- The clock in Sable House. It lacks three things, says so, takes what Link brings, and once it has all three it can be wound.
-- Its own count says what's going on, for the things that move in it (clock_part.luau): 1 to 3, that part is being put in;
-- 10, the key turns; 11, the pendulum swings; 12, the hands go to twelve
local PARTS = {
	{ item = "clock_key", fact = "key_in", says = "The key goes in as if it had never been away.", from = vector.create(46, 74, 40), at = vector.create(0, 60, -80) },
	{ item = "clock_pendulum", fact = "pendulum_in", says = "The pendulum hangs behind the glass again. It does not move yet.", from = vector.create(50, 190, 110), at = vector.create(0, 200, -100) },
	{ item = "clock_hand", fact = "hand_in", says = "The hand slides onto its pin, under the other. Both of them point up.", from = vector.create(34, 330, 60), at = vector.create(0, 342, -75) },
}
local busy = false

function on_start(me)
	me:button("check")
	me:set("count", 0)
end

local function missing()
	local t = {}
	if not world.is("key_in") then
		table.insert(t, "There is a keyhole, and no key in it.")
	end
	if not world.is("pendulum_in") then
		table.insert(t, "Behind the glass there is a hook, and nothing hangs from it.")
	end
	if not world.is("hand_in") then
		table.insert(t, "On its face there is one hand. There ought to be two.")
	end
	return t
end

-- One stroke, 0.8 seconds of it. The bell is one of the sounds that never end: with me:sound it would strike every two seconds for good
local function strike(me)
	world.shake(2, 0.3)
	for i = 1, 16 do
		me:hum("NA_SE_EV_SHIP_BELL")
		wait()
	end
end

local function wind(me)
	world.watch(vector.create(40, 84, 10), PARTS[1].at, 3.4)
	wait(0.6)
	me:set("count", 10)
	wait(2.4)
	world.watch(vector.create(30, 210, 90), PARTS[2].at, 3.4)
	wait(0.4)
	me:set("count", 11)
	wait(2.8)
	world.watch(vector.create(16, 336, 40), PARTS[3].at, 4.2)
	wait(0.8)
	me:set("count", 12)
	wait(2.2)
	strike(me)
	wait(0.3)
	world.watch(vector.create(90, 70, 200), vector.create(0, 300, -90), 4)
	strike(me)
	wait(0.8)
	strike(me)
	wait(0.2)
	link:go_to("manor_awake.clock", "white")
end

function on_talk(me)
	if busy then
		return
	end
	busy = true
	local before = #missing()
	for i, p in PARTS do
		if world.is("has " .. p.item) then
			link:take(p.item)
			me:set("count", i)
			world.watch(p.from, p.at, 3)
			world.set(p.fact, 1)
			wait(2.6)
			me:set("count", 0)
			world.set("knows_clock", 1)
			me:say(p.says)
		end
	end
	local t = missing()
	if #t == 0 then
		if me:ask("One minute to twelve.\nWind it?", { "Yes", "Not yet" }) == 1 then
			wind(me)
		end
	elseif #t < before then
		me:say(table.concat(t, "\n\n"))
	elseif not world.is("knows_clock") then
		me:say("A clock as tall as the stair. It says one minute to twelve, and does not tick.\n\n" .. table.concat(t, "\n\n") .. "\n\nSomebody in this house may know where they went.")
		world.set("knows_clock", 1)
	else
		me:say("One minute to twelve.\n\n" .. table.concat(t, "\n\n"))
	end
	busy = false
end
