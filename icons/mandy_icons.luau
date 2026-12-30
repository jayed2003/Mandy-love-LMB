--!strict
-- Mandy icons: the "L" the game puts on Lucia's vehicles and markers (map, pause map, Scooter Bros)
-- becomes an "M" while the Mandy mod has the game's texts say Mandy; otherwise the game's own stay.
-- Changes no game file. The pictures are in scripts/mandy_icons.
-- Scooter Bros takes its "L" past the swap: for it this only loads the pictures, and mandy-love.asi
-- finds them by these names and has the app show them.

local GameUI = require("game_ui")

local LABEL = vise.joaat("BLIP_AMBIENT_LUCIA") -- the game's word "Lucia": "Mandy" once the mod has changed it
local ICONS = {
    BLIP_OVERLAY_MISSION_L = "overlay_m",
    BLIP_OVERLAY_MISSION_J_OR_L = "overlay_j_or_m",
    BLIP_AMBIENT_LUCIA = "ambient_m",
    BLIP_AMBIENT_J_OR_L = "ambient_j_or_m",
    BLIP_MISSION_LUCIA = "mission_m",
}

local PHONE = { "phone_m", "phone_j_or_m" }

local done: { [string]: boolean } = {}
local wait, tries = 0, 0
local finished = false

local function says_mandy(): boolean
    local words = buffer.create(256)
    local ok, n = pcall(vise.native.call, "VISE::_GET_TEXT_LABEL", "u32,buf,i32->i32", LABEL, words, 256)
    return ok and type(n) == "number" and n > 0
        and string.find(buffer.tostring(words), "Mandy", 1, true) ~= nil
end

vise.on_tick(function(dt: number)
    wait -= dt
    if finished or wait > 0 then
        return
    end
    wait = 2
    if not says_mandy() then
        return
    end
    tries += 1
    local left, why = 0, ""
    for stock, name in ICONS do
        if not done[stock] then
            local sprite, err = GameUI.map.sprite(name, { image = "mandy_icons/" .. name .. ".png", frame = "none" })
            local ok = false
            if sprite ~= nil then
                ok, err = GameUI.map.swap_sprite(stock, name)
            end
            done[stock] = ok
            if not ok then
                left += 1
                why = stock .. ": " .. tostring(err)
            end
        end
    end
    for _, name in PHONE do
        if not done[name] then
            local key, err = vise.gameui.picture_load("mandy_icons/" .. name .. ".png", "mandy_" .. name)
            done[name] = type(key) == "string"
            if not done[name] then
                left += 1
                why = name .. ": " .. tostring(err)
            end
        end
    end
    finished = left == 0 or tries >= 10
    if finished then
        vise.log(if left == 0 then "mandy_icons: L is now M" else `mandy_icons: {left} icon(s) not changed, {why}`)
    end
end)
