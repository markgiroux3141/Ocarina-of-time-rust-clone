-- A Goron on a chain. `says`: one after another; `free`: what he says once his ring is off the wall (shackle.luau sets his `on`).
-- Then he rolls away (roll.luau, which waits for his `count`) and isn't there any more. The last of `all` gives more than the others did
local v = me.values
local said, talking = 0, false

local function face(eyes, mouth)
	me:look(`En_Go2/eye{eyes}_mouth{mouth}`)
end

local function left()
	local n = 0
	for _, id in v.all do
		if world.get(id .. ".on") ~= 1 then n += 1 end
	end
	return n
end

local function goes()
	while talking do wait() end
	face(1, 1)
	me:play("gGoronAnim_010590")
	me:sound("NA_SE_EN_GOLON_WAKE_UP")
	wait(0.8)
	me:turn_to(link:pos(), 200)
	me:say(v.free)
	if left() == 0 then
		me:say("That was the last of us, goro.\n\nTake this. I hid it where they never look. Don't ask.")
		me:give("heart_piece")
	else
		me:drop("red_rupee")
	end
	wait(0.4)
	me:effect("dust")
	me:sound("NA_SE_EN_GOLON_SIT_DOWN")
	me:set("count", 1)
	me:remove()
end

function on_start(me)
	if me:get("on") == 1 then
		me:remove()
		return
	end
	face(v.eyes, 0)
	wait(v.late)
	me:play(v.anim)
	local t = 0
	while true do
		if me:get("on") == 1 then goes() return end
		if not talking and v.eyes ~= 3 then
			t += 1
			if t == 60 then face(3, 0) elseif t >= 63 then face(v.eyes, 0) t = math.random(0, 30) end
		end
		wait()
	end
end

function on_talk(me)
	if me:get("on") == 1 then return end
	talking = true
	face(1, 0)
	said = said % #v.says + 1
	me:say(v.says[said])
	face(v.eyes, 0)
	talking = false
end
