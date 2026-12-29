-- the part of a thing that's hit, for one that hangs from high up: it counts, and whatever has it as "by" moves. sound: what one hears
function on_hit(me)
	if me.values.sound then me:sound(me.values.sound) end
	me:set("count", ((me:get("count") or 0) + 1) % 100)
end
