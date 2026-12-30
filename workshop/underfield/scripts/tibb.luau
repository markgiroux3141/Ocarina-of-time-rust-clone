-- The boy who thinks the clock's hand is a sword. Found, he says so and has Link shut his eyes; when they open he's at the next place.
-- (He used to run there, and whoever followed him stood before a boy who wouldn't talk and wouldn't leave.)
-- found: the number the story's fact `tibb` gets then. gives: at the last place he gives in
local v = me.values
local busy = false

function on_start(me)
	while true do
		if not busy then
			me:play("idle")
			if me:near_link(130) then
				me:step_to(link:pos(), 0, 120)
			end
		end
		wait()
	end
end

-- Link is held for as long as on_talk goes on
local function hides(me)
	world.dark(3)
	wait(0.5)
	me:show(false)
	for i = 1, 7 do
		me:sound("NA_SE_PL_WALK_GROUND")
		wait(0.16)
	end
	me:sound("NA_SE_EN_STAL_WARAU")
	wait(0.7)
	world.set("tibb", v.found) -- the one at the next place is there from now on
	me:remove()
end

function on_talk(me)
	if busy then
		return
	end
	busy = true
	me:turn_to(link:pos(), 300)
	me:play("talk")
	if v.wants and not world.is(v.wants) then
		me:say(me:get("count") == 0 and v.before[1] or v.before[2])
		me:set("count", 1)
		busy = false
		return
	end
	if type(v.says) == "string" then -- (a figure of the pool brings words of its own, a list)
		me:say(v.says)
	end
	if v.asks and me:ask(v.asks, v.answers) == #v.answers then
		me:say(v.no)
		busy = false
		return
	end
	if v.gives then
		world.set("tibb", v.found)
		me:show(false)
		me:give(v.gives)
		me:remove()
		return
	end
	me:say(v.goes)
	hides(me)
end
