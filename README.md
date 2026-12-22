# Qazan - Game asset processing pipeline

One-shot asset processors for Aseprite sprites, Blender GLB meshes, FamiStudio
audio, GLSL shaders, and SVG launcher icons — available as a Rust library, CLI,
and native Lua 5.5 module.

Best paired with [Baursak](https://github.com/jedragons/baursak): Qazan integrates
directly as a native Lua module so Baursak can own caching, depfiles, and watch
mode while Qazan handles asset processing.

Example `baursak/tasks.lua`:

```lua
local qazan = require("qazan")

task("atlas", {
    args = { "source", "png", "json" },
    run = function(args)
        qazan.aseprite.atlas {
            files = { args.source },
            png = args.png,
            json = args.json,
        }
    end,
})

task("shader", {
    cache = {
        inputs = { "baursak/native/qazan.so" },
        outputs = { "target/lit.fs" },
        depfile = "target/lit.d",
    },
    run = function()
        qazan.glsl.validate {
            source = "shaders/lit.fs",
            stage = "fragment",
            output = "target/lit.fs",
            defines = { "FOG", "LIGHTS=4" },
            depfile = "target/lit.d",
        }
    end,
})
```

The same Lua module also exposes `qazan.blender.glb` and `qazan.famistudio`
(`inspect` and `export`). Run `bk --definitions` to generate LuaLS type
definitions in `meta/native/qazan.lua`. See
[baursak/native/build.lua](./baursak/native/build.lua) and
[baursak/tasks.lua](./baursak/tasks.lua) for a ready-to-run setup on Linux and
macOS.

# Installation

CLI (prebuilt binary via [cargo-binstall](https://github.com/cargo-bins/cargo-binstall), or from source):

```sh
cargo binstall qazan-cli
cargo install qazan-cli
```

Rust library:

```sh
cargo add qazan
```

# Usage

```
$ qazan --help
Usage: qazan <COMMAND>

Commands:
  aseprite    Export Aseprite sprites
  blender     Export Blender objects
  famistudio  Inspect FamiStudio projects and export songs
  icons       Generate launcher icons from two square SVGs
  glsl        Process GLSL shaders
  help        Print this message or the help of the given subcommand(s)

Options:
  -h, --help  Print help
```

External tools are only needed for the processors that wrap them: `blender`
(`blender`), `FamiStudio` / `FAMISTUDIO` (`famistudio`), and `glslangValidator`
(`glsl`).

# License

MIT, see [LICENSE](./LICENSE)
