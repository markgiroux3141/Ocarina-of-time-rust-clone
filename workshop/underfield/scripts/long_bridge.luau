-- the long bridge to walk on, once it hangs level: until then its pieces are seen instead (span_bit.luau). by: what hauls it up, opens: what lets that fall
function on_start(me)
	local v = me.values
	if not (world.is(v.opens) and world.get(v.by .. ".on") == 1) then
		me:show(false)
		me:scale(vector.create(1, 0.02, 0.02))
		wait_until(function() return world.is(v.opens) and world.get(v.by .. ".on") == 1 end)
	end
	me:show(true)
	me:scale(vector.create(1, 1, 1))
end
