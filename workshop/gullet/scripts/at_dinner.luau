-- what one hears at the table
function on_start(me)
	local what = { "NA_SE_EN_DEADHAND_BITE", "NA_SE_EN_MGANON_BREATH", "NA_SE_EN_DEADHAND_BITE", "NA_SE_EN_PO_LAUGH", "NA_SE_EN_STAL_WARAU", "NA_SE_EV_JABJAB_BREATHE" }
	wait(8)
	while true do
		wait(2 + math.random() * 5)
		if link:pos().z < 1750 then world.sound(what[math.random(#what)]) end
	end
end
