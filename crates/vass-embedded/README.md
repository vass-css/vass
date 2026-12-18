# VASS Embedded

Use VASS as an in-process Rust library instead of spawning the `vass` CLI.

## Add the dependency

```toml
[dependencies]
vass-embedded = { path = "../vass-embedded" }
vass-core = { path = "../vass-core" }
vass-transpiler = { path = "../vass-transpiler" }
```

## Compile source text

```rust
use vass_core::ast::input::Syntax;
use vass_embedded::{CompileOptions, compile_string};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = ".card { color: red; }";
    let css = compile_string(source, Syntax::Braces, &CompileOptions::default())?;
    print!("{css}");
    Ok(())
}
```

## Compile a file and resolve relative imports

```rust
use std::path::Path;
use vass_embedded::{CompileOptions, compile_file};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let css = compile_file(Path::new("src/main.vcss"), &CompileOptions::default())?;
    std::fs::write("dist/main.css", css)?;
    Ok(())
}
```

The entry file determines the base directory for relative `@use`, `@forward`,
and `@import` resolution. Additional search directories can be supplied with
`CompileOptions::load_paths`. Choose `OutputStyle::Compressed` when a compact
CSS string is required.

The API returns structured `Error` variants for I/O, parse, and evaluation
failures. It does not spawn a subprocess.

## Verification

Run the crate and its external-consumer tests with:

```sh
cargo test --locked -p vass-embedded
```
