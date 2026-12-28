-- over the water
function on_start(me)
	while true do
		wait(6 + math.random() * 8)
		if link:pos().z > 4080 and link:pos().z < 5280 then world.sound(math.random() < 0.5 and "NA_SE_EN_REDEAD_CRY" or "NA_SE_EN_PO_LAUGH") end
	end
end
