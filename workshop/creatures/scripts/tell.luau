-- Someone who has something to say: a list of talks, one each time he's spoken to; the last again and again.
local v = me.values
local said, talking = 0, false

function on_start(me)
	local facing = me:facing()
	while true do
		if talking then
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
			if not talking then
				me:step_to(me:home(), 0, 0)
				me:face(facing)
			end
			wait(0.5)
		end
	end
end

function on_talk(me)
	talking = true
	if v.voice then
		me:sound(v.voice)
	end
	me:turn_to(link:pos(), 220)
	me:play("talk")
	said = math.min(said + 1, #v.says)
	me:say(v.says[said])
	me:play("idle")
	talking = false
end

function on_hit(me)
	if not talking then
		me:sound(v.hurt or "NA_SE_EN_REDEAD_DAMAGE")
		me:play_once("talk", 2.5)
		me:play("idle")
	end
end
