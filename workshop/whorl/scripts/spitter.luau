-- sits where it is, and spits at whoever it sees. Near by it's all shell. What it spits comes back off a shield, and that's the
-- end of it; so is a seed from the slingshot, while it's out. `level`: it stays shut while Link is more than that below it.
-- `ax`, `az`: it spits only at who's on that side of it, and looks at the others Its gob is a thing of its own (`gob`), and tells it through `count`
local v = me.values
local down, open = false, false
-- behind a wall it isn't there for him: no fighting music through the rock
local out_of_sight, low = 0, false
local function walled(me)
	out_of_sight = me:sees_link() and 0 or out_of_sight + 1
	if low ~= (out_of_sight > 20) then
		low = not low
		me:lie_low(low)
	end
end
local function ahead(me)
	if not v.ax then return true end
	local d = link:pos() - me:pos()
	return d.x * v.ax + d.z * v.az > 0
end
function on_start(me)
	me:guard(true)
	local cool = math.random(15, 35)
	local hid = false
	while not down do
		if me:get("count") == 1 then break end
		walled(me)
		local near = me:link_distance() < (v.near or 105) or v.level and link:pos().y < me:pos().y - v.level
		if near then
			if not hid then
				me:sound("NA_SE_EN_NUTS_DOWN")
				hid = true
				open = false
			end
			me:play("hide")
			wait(0.2)
		else
			if hid then
				wait(0.7)
				me:sound("NA_SE_EN_NUTS_UP")
				hid = false
				cool = 14
			end
			me:play("idle")
			open = true
			me:step_to(link:pos(), 0, 110)
			cool -= 1
			if cool <= 0 and ahead(me) and me:near_link(v.sees or 620) and me:sees_link() and world.get(v.gob .. ".on") ~= 1 then
				me:begin("raise")
				me:sound("NA_SE_EN_OCTAROCK_FLOAT")
				for _ = 1, 15 do
					me:step_to(link:pos(), 0, 150)
					if me:get("count") == 1 or down then break end
					wait()
				end
				if me:get("count") == 1 or down then break end
				me:begin("blow")
				me:sound("NA_SE_EN_NUTS_THROW")
				world.set(v.gob .. ".on", true)
				wait(1)
				cool = math.random(12, 34)
			end
			wait()
		end
	end
	-- it's had enough
	open = false
	me:lie_low(true)
	me:sound("NA_SE_EN_DAIOCTA_DAMAGE")
	me:play("flop")
	for i = 1, 26 do
		me:tilt(0, 6 * math.sin(i * 0.9) * math.exp(-i * 0.06))
		wait()
	end
	me:sound("NA_SE_EN_OCTAROCK_DEAD2")
	me:drop(v.holds or "recovery_heart")
	me:set("on", true)
	for i = 1, 16 do
		local k = 1 - i / 16
		me:scale(vector.create(0.01 * (1 + 0.3 * (1 - k)), 0.01 * k * k, 0.01 * (1 + 0.3 * (1 - k))))
		if i % 4 == 1 then me:effect("dust", me:pos() + vector.create(0, 20 * k, 0), 1.2) end
		wait()
	end
	me:remove()
end
function on_hit(me, by)
	if (by == "slingshot" or by == "arrow") and open then
		down = true
	else
		me:sound("NA_SE_IT_SHIELD_REFLECT_SW")
	end
end
