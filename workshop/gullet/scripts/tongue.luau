-- out of a mouth in the wall, and in again with whatever stands on it
function on_start(me)
	local home, v = me:home(), me.values
	local function at(k, y) me:put(home + vector.create(v.by * k, y or 0, 0)) end
	at(1)
	wait(v.late)
	while true do
		if me:link_distance() > 1300 then
			wait(0.4)
		else
			me:sound("NA_SE_EN_PO_LAUGH")
			for i = 1, 14 do
				local k = i / 14
				at((1 - k) * (1 - k))
				wait()
			end
			local n = math.floor(v.out * 20)
			for i = 1, n do
				-- it shivers before it goes in
				at(0, i > n - 14 and math.sin(i * 2.2) * 1.6 or math.sin(i * 0.12) * 1.5)
				wait()
			end
			me:sound("NA_SE_EN_DEADHAND_HAND_AT")
			for i = 1, 12 do
				at((i / 12) ^ 1.6)
				wait()
			end
			if me:link_on() then
				me:sound("NA_SE_EN_DEADHAND_BITE")
				link:hurt(1)
			end
			wait(v.inside)
		end
	end
end
