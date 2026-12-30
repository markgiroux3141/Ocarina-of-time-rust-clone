-- the rope from the roof down to the load. Its model hangs down, 100 long
function on_start(me)
	local v = me.values
	local top = me:home().y
	while true do
		me:scale(vector.create(1, (top - (world.get(v.by .. ".count") or top * 10 - 1000) / 10) / 100, 1))
		wait()
	end
end
