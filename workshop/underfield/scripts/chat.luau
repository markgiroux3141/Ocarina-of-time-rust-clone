-- Someone with a part in the story. lines are tried from the top: the first whose `when` holds is said, and `then_` goes on to the line called so.
-- With none that holds, says is a list: one each time, the last again and again. (tell.luau is the same without the story.)
-- a line: id, when, once (only the first time Link asks, until he comes again), says, asks and answers {says, then_}, takes, gives, sets {fact = number}, sound, then_
local v = me.values
local said, talking, heard = 0, false, {}

local function find(id)
	for _, line in v.lines do
		if line.id == id and not (id == nil and line.once and heard[line]) and (not line.when or world.is(line.when)) then
			return line
		end
	end
	return nil
end

function on_start(me)
	local facing = me:facing()
	if v.lies then
		me:tilt(v.lies, 0)
	end
	while true do
		if talking or v.stays then
			if not talking then
				me:play("idle")
			end
			wait(0.2)
		elseif v.watches and me:near_link(v.watches) then
			me:play("idle")
			me:step_to(link:pos(), 0, 70)
			wait()
		elseif v.walks then
			for _, point in me:path() do
				while not talking and not (v.watches and me:near_link(v.watches)) do
					me:play("walk", math.clamp(v.walks / (v.pace or 40), 0.6, 2.5))
					if me:step_to(point, v.walks, 180) < 2 then
						break
					end
					wait()
				end
				wait()
			end
		else
			me:play("idle")
			me:step_to(me:home(), 0, 0)
			me:face(facing)
			wait(0.5)
		end
	end
end

function on_talk(me)
	talking = true
	if v.voice then
		me:sound(v.voice)
	end
	if not v.stays then
		me:turn_to(link:pos(), 220)
	end
	local line = find(nil)
	if not line and v.says then
		me:play("talk")
		said = math.min(said + 1, #v.says)
		me:say(v.says[said])
	end
	while line do
		heard[line] = true
		me:play("talk")
		if line.sound then
			me:sound(line.sound)
		end
		if line.says then
			me:say(line.says)
		end
		local on = line.then_
		if line.asks then
			local words = {}
			for i, a in line.answers do
				words[i] = a.says
			end
			on = line.answers[me:ask(line.asks, words)].then_
		end
		for fact, n in line.sets or {} do
			world.set(fact, n)
		end
		if line.takes then
			link:take(line.takes)
		end
		if line.gives then
			me:play("idle")
			me:give(line.gives)
		end
		line = on and find(on) or nil
	end
	me:play("idle")
	talking = false
end

function on_hit(me)
	if not talking then
		me:sound(v.hurt or "NA_SE_EN_REDEAD_DAMAGE")
		if not v.stays then
			me:play_once("talk", 2.5)
			me:play("idle")
		end
	end
end
