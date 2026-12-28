-- hangs from the host's head
function on_start(me)
	local open, t = 0, 0
	while true do
		local n = world.get("host_head.count")
		t += 0.05
		local want = n == 1 and 20 + math.sin(t * 9) * 9 or (n == 2 and 12 + math.sin(t * 0.8) * 5 or 0)
		open += (want - open) * 0.3
		me:tilt((n > 0 and 14 or 4) + open, 0)
		wait()
	end
end
