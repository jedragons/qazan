use std::path::PathBuf;

use asset_pipeline::famistudio;
use mlua::{Error, Lua, MultiValue, Result, Table, Value};

use super::{job, report_value, string};

pub(super) fn module(lua: &Lua) -> Result<Table> {
    let module = lua.create_table()?;
    module.set("inspect", job::wrap(lua, inspect)?)?;
    module.set("export", job::wrap(lua, export)?)?;
    Ok(module)
}

fn project_value(lua: &Lua, metadata: famistudio::Project) -> Result<Value> {
    let songs = lua.create_table()?;
    for song in metadata.songs {
        let entry = lua.create_table()?;
        entry.set("index", song.index)?;
        entry.set("name", song.name)?;
        entry.set("length_patterns", song.length_patterns)?;
        entry.set("loop_point", song.loop_point)?;
        songs.push(entry)?;
    }

    let result = lua.create_table()?;
    result.set("name", metadata.name)?;
    result.set("songs", songs)?;
    result.set("instruments", metadata.instruments)?;
    Ok(Value::Table(result))
}

fn inspect(lua: &Lua, mut args: MultiValue) -> Result<Value> {
    let [Value::Table(options)] = args.make_contiguous() else {
        return Err(Error::runtime(
            "Expected one famistudio.inspect options table",
        ));
    };

    let mut project = None;
    for pair in options.pairs::<Value, Value>() {
        let (key, value) = pair?;
        let key = string(key, "option name")?;
        match key.as_str() {
            "project" => project = Some(string(value, "project")?),
            _ => {
                return Err(Error::runtime(format!(
                    "Unknown famistudio.inspect option {key:?}"
                )));
            }
        }
    }

    let project = PathBuf::from(
        project.ok_or_else(|| Error::runtime("Missing famistudio.inspect option project"))?,
    );

    job::spawn(lua, project_value, move || famistudio::inspect(&project))
}

fn export(lua: &Lua, mut args: MultiValue) -> Result<Value> {
    let [Value::Table(options)] = args.make_contiguous() else {
        return Err(Error::runtime(
            "Expected one famistudio.export options table",
        ));
    };

    let mut project = None;
    let mut song = None;
    let mut output = None;
    let mut intro = None;
    let mut audio = famistudio::AudioOptions::default();

    for pair in options.pairs::<Value, Value>() {
        let (key, value) = pair?;
        let key = string(key, "option name")?;
        match key.as_str() {
            "project" => project = Some(string(value, "project")?),
            "song" => song = Some(integer(value, "song")?),
            "output" => output = Some(string(value, "output")?),
            "intro" => intro = Some(string(value, "intro")?),
            "sample_rate" => audio.sample_rate = integer(value, "sample_rate")?,
            "bitrate" => audio.bitrate_kbps = Some(integer(value, "bitrate")?),
            "channels" => audio.channel_mask = Some(integer(value, "channels")?),
            "loops" => audio.loops = integer(value, "loops")?,
            _ => {
                return Err(Error::runtime(format!(
                    "Unknown famistudio.export option {key:?}"
                )));
            }
        }
    }

    let project = PathBuf::from(
        project.ok_or_else(|| Error::runtime("Missing famistudio.export option project"))?,
    );
    let song = song.ok_or_else(|| Error::runtime("Missing famistudio.export option song"))?;
    let output = PathBuf::from(
        output.ok_or_else(|| Error::runtime("Missing famistudio.export option output"))?,
    );
    let intro = intro.map(PathBuf::from);

    job::spawn(lua, report_value, move || match intro {
        Some(path) => famistudio::export_song_with_intro(&project, song, &output, &path, &audio),
        None => famistudio::export_song(&project, song, &output, &audio),
    })
}

fn integer<T: TryFrom<i64>>(value: Value, field: &str) -> Result<T> {
    let Value::Integer(value) = value else {
        return Err(Error::runtime(format!("Expected an integer for {field}")));
    };
    T::try_from(value).map_err(|_| Error::runtime(format!("Integer out of range for {field}")))
}
