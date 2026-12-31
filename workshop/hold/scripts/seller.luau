-- Somebody who sells one thing. `says`: before he talks business; `ask`: what it is and what it costs; `price`; `gives`: an item, or `drops`: something
-- that falls, `many` of it. `sold`, `poor`: what he says then. `unless`: a condition under which he won't sell, with `got` for why. `once`: only one of it, and `had` is said ever after
local v = me.values
local met = false

function on_start(me)
	me:play("idle")
end

function on_talk(me)
	me:turn_to(link:pos(), 200)
	me:play("talk")
	if v.once and me:get("on") == 1 then
		me:say(v.had)
	else
		if not met then
			for _, line in v.says do me:say(line) end
			met = true
		end
		if me:ask(v.ask, { "Buy", "Don't buy" }) == 1 then
			if v.unless and world.is(v.unless) then
				me:say(v.got)
			elseif link:pay(v.price) then
				me:sound("NA_SE_SY_GET_RUPY")
				if v.once then me:set("on", true) end
				if v.gives then me:give(v.gives) end
				if v.drops then -- over the counter, to his side of it
					local over = me:pos() + (link:pos() - me:pos()) * 0.95 + vector.create(0, 30, 0)
					for _ = 1, v.many or 1 do me:drop(v.drops, over) end
				end
				me:say(v.sold)
			else
				me:say(v.poor)
			end
		end
	end
	me:play("idle")
end
