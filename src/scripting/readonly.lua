local next, rawlen, setmetatable, error = next, rawlen, setmetatable, error

local function reject_write()
    error("Engine and simulation libraries are read-only.", 2)
end

return function(contents, load_state)
    local function iterate(_, key)
        return next(contents, key)
    end

    local index = contents
    if load_state then
        index = function(_, key)
            if key == "state" and load_state then
                contents.state = load_state()
                load_state = nil
            end
            return contents[key]
        end
    end

    return setmetatable({}, {
        __index = index,
        __newindex = reject_write,
        __len = function() return rawlen(contents) end,
        __pairs = function()
            if load_state then index(nil, "state") end
            return iterate, nil, nil
        end,
        __metatable = false,
        ["kinematic.readonly"] = true,
    })
end
