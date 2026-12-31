-- One of the watch. He walks his way round, and is rude to whoever speaks to him.
-- While the trial is on (gateman.luau, the fact `trial`): if he sees Link before him, he shouts and looks; a moment later he comes. He's slower
-- than Link, and gives up when he hasn't seen him for a while. Whoever he catches is put back at `post`, on this same ring
local v = me.values
local said, talking = 0, false

local function sees()
	if world.get(v.trial) ~= 1 or not me:near_link(v.sees) then return false end
	local d, f = link:pos() - me:pos(), math.rad(me:facing())
	local ahead = (d.x * math.sin(f) - d.z * math.cos(f)) / math.max(vector.magnitude(d), 1)
	return (ahead > 0.45 or me:near_link(90)) and math.abs(d.y) < 120 and me:sees_link()
end

local function after_him()
	me:sound(v.shout)
	me:play("idle")
	me:turn_to(link:pos(), 260)
	me:play("talk", 1.4)
	wait(1.1) -- time to get behind something
	if not sees() then return end
	local lost = 0
	while lost < 40 do
		if talking then return end
		if sees() then lost = 0 else lost += 1 end
		if me:near_link(96) then
			me:play("talk", 1.6)
			me:say(v.out)
			link:go_to(v.post)
			return
		end
		me:play("walk", v.runs / v.pace)
		me:step_to(link:pos(), v.runs, 200)
		wait()
	end
	me:play("idle")
	wait(1.5)
end

function on_start(me)
	while true do
		for _, point in me:path() do
			while true do
				while talking do wait() end
				if sees() then after_him() end
				me:play("walk", v.walks / v.pace)
				if me:step_to(point, v.walks, 180) < 2 then break end
				wait()
			end
			wait()
		end
	end
end

function on_talk(me)
	talking = true
	me:turn_to(link:pos(), 220)
	me:play("talk")
	said = math.min(said + 1, #v.says)
	me:say(v.says[said])
	me:play("idle")
	talking = false
end

function on_hit(me)
	me:sound(v.hurt or v.shout)
end
