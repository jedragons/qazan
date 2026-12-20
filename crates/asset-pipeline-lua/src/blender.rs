use std::path::PathBuf;

use mlua::{Error, Lua, MultiValue, Result, Table, Value};

use super::{job, report_value, string};

pub(super) fn module(lua: &Lua) -> Result<Table> {
    let module = lua.create_table()?;
    module.set("glb", job::wrap(lua, glb)?)?;
    Ok(module)
}

fn glb(lua: &Lua, mut args: MultiValue) -> Result<Value> {
    let [Value::Table(options)] = args.make_contiguous() else {
        return Err(Error::runtime("Expected one Blender GLB options table"));
    };

    let mut blend = None;
    let mut object = None;
    let mut output = None;

    for pair in options.pairs::<Value, Value>() {
        let (key, value) = pair?;
        let key = string(key, "option name")?;
        match key.as_str() {
            "blend" => blend = Some(string(value, "blend")?),
            "object" => object = Some(string(value, "object")?),
            "output" => output = Some(string(value, "output")?),
            _ => return Err(Error::runtime(format!("Unknown GLB option {key:?}"))),
        }
    }

    let blend = PathBuf::from(blend.ok_or_else(|| Error::runtime("Missing GLB option blend"))?);
    let object = object.ok_or_else(|| Error::runtime("Missing GLB option object"))?;
    let output = PathBuf::from(output.ok_or_else(|| Error::runtime("Missing GLB option output"))?);

    job::spawn(lua, report_value, move || {
        asset_pipeline::blender::export_glb(&blend, &object, &output)
    })
}
