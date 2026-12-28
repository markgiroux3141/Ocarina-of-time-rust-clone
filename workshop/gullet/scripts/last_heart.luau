-- where the heart can be struck. Every blow hurts Link as well. `count`: how many it has had
local ended = false
function on_start(me) end
function on_hit(me, by)
	if ended then return end
	local n = me:get("count") + 1
	ended = n >= me.values.ends
	me:set("count", n)
	me:sound("NA_SE_EN_MGANON_DAMAGE")
	world.shake(4 + n * 2, 0.8)
	-- whose is it?
	link:hurt(0.5)
	if ended then
		me:sound("NA_SE_EN_MGANON_ROAR")
		wait(0.3)
		me:set("on", true)
	else
		wait(0.8)
	end
end
