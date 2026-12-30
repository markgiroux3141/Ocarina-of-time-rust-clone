-- Somebody at work: his idle movement is the work, `long` updates of it, and in it a blow lands at each of `hits` (seconds in).
-- He stops for whoever speaks to him, and goes on again. `sound`: of a blow; `ahead`, `high`: where the dust comes from
local v = me.values
local said, talking = 0, false

local function lands(me, facing)
	if not me:near_link(v.heard or 520) then return end
	me:sound(v.sound)
	if v.ahead then
		local a = math.rad(facing)
		me:effect("dust", me:pos() + vector.create(math.sin(a) * v.ahead, v.high, -math.cos(a) * v.ahead), v.dust or 0.3)
	end
end

function on_start(me)
	local facing = me:facing()
	while true do
		while talking do wait() end
		if math.abs((me:facing() - facing + 180) % 360 - 180) > 1 then me:turn_to(facing, 160) end
		if not talking then me:begin("idle") end
		local n = 1
		for t = 1, v.long do
			if talking then break end
			if v.hits[n] and t >= v.hits[n] * 20 then
				lands(me, facing)
				n += 1
			end
			wait()
		end
	end
end

function on_talk(me)
	talking = true
	me:sound(v.voice)
	me:turn_to(link:pos(), 200)
	me:play("talk")
	said = math.min(said + 1, #v.says)
	me:say(v.says[said])
	me:play("idle")
	talking = false
end

function on_hit(me)
	if not talking then me:sound(v.hurt) end
end
