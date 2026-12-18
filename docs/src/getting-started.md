# Getting Started with VASS

VASS compiles indented `.vass` or braced `.vcss` source files to CSS. It is
under active development and is not a drop-in Sass replacement.

## Build the CLI

There is no crates.io package, npm package, or prebuilt GitHub release yet. Build
the CLI from the repository:

```sh
git clone https://github.com/vass-css/vass.git
cd vass
cargo build --release --locked -p vass
```

The executable is `target/release/vass` (`target\release\vass.exe` on Windows).
Check it is available with:

```sh
./target/release/vass --version
```

## Create a stylesheet

Save this as `main.vass`:

```vass
$brand: oklch(65% 0.18 255)
$space: 1rem

.card
  padding: $space
  color: white
  background: $brand

  &:hover
    background: color-mix(in oklch, $brand, black 12%)
```

## Compile to CSS

```sh
./target/release/vass compile main.vass --output main.css
```

Use the same command with a `.vcss` input for the braced syntax. Run
`vass compile --help` to see the available compiler options.

## Watch for changes

To recompile stylesheets as files change:

```sh
./target/release/vass watch main.vass --output main.css
```

## Next steps

- Read the [migration guide](migrating.md) before porting Sass stylesheets.
- Explore the [architecture overview](../architecture.md).
- See the [README](../../README.md) for feature scope, development checks, and
  known limitations.
