local qazan = require("qazan")
local text = qazan.baursak_meta()
assert(text:match("^%-%-%-@meta qazan\n"))
local stub = assert(load(text, "qazan.lua", "t", {}))()

-- Keep the stub and the native module in sync in both directions.
local function compare(actual, declared, path)
    assert(type(actual) == type(declared), path)
    if type(actual) == "table" then
        for key, value in pairs(actual) do
            compare(value, declared[key], path .. "." .. key)
        end
        for key in pairs(declared) do
            assert(actual[key] ~= nil, path .. "." .. key)
        end
    end
end

compare(qazan, stub, "qazan")
