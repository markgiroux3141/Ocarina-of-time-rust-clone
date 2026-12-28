-- the heart as one sees it. It beats faster with every blow
function on_start(me)
	local had = 0
	while world.get("last_heart.on") == 0 do
		local n = world.get("last_heart.count")
		if n > had then
			had = n
			for i = 1, 14 do
				local k = math.sin(i * 1.7) * (15 - i) * 0.018
				me:scale(vector.create(1 + k, 1 - k, 1 + k))
				wait()
			end
		end
		for i, k in { 1.05, 1.13, 1.16, 1.08, 1.02, 1.07, 1.09, 1.03, 1 } do
			me:scale(vector.create(k, 2 - k * 0.98, k))
			if i == 2 and me:link_distance() < 900 then
				me:sound("NA_SE_EV_JABJAB_BREATHE")
				world.shake(1 + n, 0.15)
			end
			wait()
		end
		for i = 1, 15 - n * 5 do
			if world.get("last_heart.count") > had then break end
			wait()
		end
	end
	me:show(false)
end
