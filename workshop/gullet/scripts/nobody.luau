-- an empty cell with DONT TURN AROUND on its wall: something breathes just behind whoever reads it
function on_start(me)
	wait_until(function() return me:near_link(120) end)
	wait(1.5)
	local f = math.rad(link:facing())
	me:put(link:pos() - vector.create(math.sin(f), 0, -math.cos(f)) * 60)
	me:sound("NA_SE_EN_MIMICK_BREATH")
	wait(2.2)
	me:sound("NA_SE_EN_STALWALL_LAUGH")
end
