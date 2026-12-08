# ACIS Importer

Opens ACIS files (`.sat` text, `.sab` binary) in SolidCraft as exact solids. ACIS is the B-rep
format many 3D modellers save and exchange solids in; the same records sit inside 3D DWG and DXF
drawings.

This is a plugin for [SolidCraft](https://github.com/tangency-labs/solidcraft) by Tangency Labs, the open-source
parametric CAD app. It is made by [DraftCraft Engineering Ventures {D.E.V.}](https://github.com/DraftCraft-DEV) and is not
part of SolidCraft or made by Tangency Labs. Its partner, the
[ACIS Exporter](https://github.com/DraftCraft-DEV/acis-export-plugin), does the other direction.

It uses only SolidCraft's public plugin interface (`formats@0.2`), runs in SolidCraft's sandbox with no
network and no file access of its own, and needs SolidCraft 0.54.0 or later.

## Install

1. Download `acis-importer.zip` from the [latest release](https://github.com/DraftCraft-DEV/acis-import-plugin/releases/latest).
2. In SolidCraft, open **Preferences › Plugins**, choose **Install plugin…** and pick the `.zip`.
3. The confirmation screen shows what the plugin asks for; **Install** approves it.

SolidCraft then offers new releases of this repository on the plugin's card.

## What the importer makes

File › Open of a `.sat` or `.sab` file opens a **new design** with one **Import** feature named after
the file. It holds the file's solids as STEP text, the way SolidCraft keeps every imported B-rep, so:

- the solids are exact: planes, cylinders, cones, spheres, tori and B-spline surfaces, trimmed by
  the file's own curves on the surfaces;
- later features (holes, fillets, cuts, joins) build on them like on any imported STEP part;
- the design reopens without the original file.

Each ACIS body becomes one solid, named after the file (`plate`, or `plate 1`, `plate 2` … when the
file holds several). A body the file places with a transform (moved, turned or mirrored) comes in
where the file puts it. A file whose unit is not the millimetre (inches, metres) is scaled to
millimetres, and the import report says so (`acis.units`).

The reader takes every ACIS dialect it meets: Spatial's save formats and Autodesk's ShapeManager
ones, text or binary, plain or scrambled. A file without a solid, or one that is not ACIS, is
refused with the reason. Files are limited to 64 MiB.

## Build and test

Needs Rust with the `wasm32-unknown-unknown` target, [`wasm-tools`](https://github.com/bytecodealliance/wasm-tools)
and the `solidcraft-cli` of a SolidCraft release (v0.54.1 or later).

```sh
cargo test                                          # the translator and the design, natively
scripts/build.sh                                    # the component and target/acis-importer.zip
solidcraft-cli plugin check acis-importer
solidcraft-cli plugin test acis-importer --require-cases   # the test cases on the real SolidCraft host
```

`shared/acis/` is the ACIS translator, ACIS to STEP and STEP to ACIS. The importer and the exporter
carry the same folder, kept in step. It was ported from DraftCraft's ACIS translator and is the same
code SteelCraft uses for its own `.sat` and `.sab` support. It reads ACIS records with
[cadmpeg-asm](https://crates.io/crates/cadmpeg-asm) and builds and checks the solids with
[solidcore](https://github.com/tangency-labs/solidcore), SolidCraft's own kernel.

The test files in `acis-importer/tests` were written by the partner exporter's writer from solids
made in code; none comes from another program.

## Releasing

Set `version` in `acis-importer/plugin.json` and `Cargo.toml`, add its section to `CHANGELOG.md`, then push a tag
`v<version>`. The release workflow checks, tests and publishes `acis-importer.zip`.

## Credits

Made by DraftCraft Engineering Ventures ({D.E.V.}) for SteelCraft (by D.E.V.) and the SolidCraft community.

SolidCraft is Tangency Labs' project and name; ACIS is Spatial Corp.'s format and name. This plugin uses
them only to say what it is for, and is not made by or affiliated with either.

## Licence

Copyright (c) 2026 DraftCraft Engineering Ventures {D.E.V.} and contributors.

Licensed under either of

- the Apache License, Version 2.0 ([`LICENSE-APACHE`](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>), or
- the MIT License ([`LICENSE-MIT`](LICENSE-MIT) or <https://opensource.org/licenses/MIT>),

at your option, the same terms as SolidCraft and every DraftCraft Engineering Ventures project.

The plugin's package links cadmpeg-asm and solidcore, both under the Apache License 2.0; the package as
a whole may be used under the Apache License 2.0.

Unless you explicitly state otherwise, any contribution you intentionally submit for inclusion in this
work, as defined in the Apache-2.0 licence, shall be dual licensed as above, without any additional
terms or conditions.

`NOTICE` and `ATTRIBUTION.md` list the third-party material and its licences.
