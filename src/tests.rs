// Copyright (c) 2026 DraftCraft Engineering Ventures {D.E.V.} and contributors.
// SPDX-License-Identifier: MIT OR Apache-2.0

use serde_json::Value;
use solidcore_ops as ops;

use super::*;

/// A 100 x 60 x 40 mm box written as ACIS, text or binary.
fn box_file(binary: bool) -> Vec<u8> {
    let b = ops::make_box([0.0, 0.0, 0.0], [100.0, 60.0, 40.0]).expect("box");
    let step = solidcore_step::write::product::solidcore_bodies(&[("block", &b)], &solidcore_step::write::product::Header::default()).expect("STEP");
    acis::from_step(&step, binary).expect("ACIS")
}

#[test]
fn a_file_becomes_one_import_feature_named_after_it() {
    for (binary, file, what) in [(false, "/parts/Base Plate.sat", "text"), (true, "block.SAB", "binary")] {
        let done = convert(&box_file(binary), file).expect("convert");
        let design: Value = serde_json::from_str(&done.design).expect("design JSON");
        let stem = if binary { "block" } else { "Base Plate" };
        assert_eq!(design["format"], "solidcraft/57");
        assert_eq!(design["name"], stem);
        let features = design["features"].as_array().expect("features");
        assert_eq!(features.len(), 1);
        assert_eq!(features[0]["type"], "import");
        assert_eq!(features[0]["file"], file.rsplit('/').next().unwrap_or(file));
        let step = features[0]["step"].as_str().expect("STEP text");
        assert!(step.starts_with("ISO-10303-21;") && step.contains("MANIFOLD_SOLID_BREP"), "{file}");
        let report: Value = serde_json::from_str(&done.report).expect("report JSON");
        assert_eq!(report["summary"], format!("1 solid(s) from an ACIS {what} file"));
        assert_eq!(report["items"].as_array().map(Vec::len), Some(0), "{file}: a file in mm needs no note");
    }
}

#[test]
fn a_file_in_inches_is_scaled_and_says_so() {
    let sat = String::from_utf8(box_file(false)).expect("SAT text");
    // The header's third line starts with the unit's size in millimetres.
    let mut lines: Vec<String> = sat.lines().map(str::to_string).collect();
    let rest = lines[2].split_once(' ').map(|(_, r)| r.to_string()).expect("unit line");
    lines[2] = format!("25.4 {rest}");
    let done = convert((lines.join("\n") + "\n").as_bytes(), "inch.sat").expect("convert");
    let report: Value = serde_json::from_str(&done.report).expect("report JSON");
    assert_eq!(report["details"]["mm_per_unit"], 25.4);
    assert_eq!(report["items"][0]["code"], "acis.units");
    assert!(report["items"][0]["message"].as_str().is_some_and(|m| m.contains("25.4 mm")), "{report}");
}

#[test]
fn hostile_files_are_refused_not_panicked_on() {
    for bytes in [&b""[..], b"700 0 1 0", b"ACIS BinaryFile", b"\xff\xfe\x00garbage", b"400 0 1 0\n#\n"] {
        assert!(convert(bytes, "x.sat").is_err(), "{bytes:?}");
    }
    assert!(convert(&vec![b' '; MAX_FILE_BYTES + 1], "big.sat").is_err());
}

/// Writes the package's test files (`acis-importer/tests`) with the translator's own writer, from
/// solids made here: `cargo test -- --ignored write_test_files`. A 300 x 200 x 20 mm base plate
/// with four 22 mm holes, as SAT; the plate and a 60 mm pipe (5 mm wall, 400 mm long), as SAB.
#[test]
#[ignore = "writes the test files"]
fn write_test_files() {
    let mut plate = ops::make_box([0.0, 0.0, 0.0], [300.0, 200.0, 20.0]).expect("plate");
    for (x, y) in [(40.0, 40.0), (260.0, 40.0), (40.0, 160.0), (260.0, 160.0)] {
        let hole = ops::make_cylinder([x, y, -5.0], 11.0, 30.0).expect("hole");
        plate = ops::boolean::boolean(plate, hole, ops::boolean::BooleanOp::Subtract).expect("cut").expect("solid");
    }
    let pipe = ops::make_cylinder([500.0, 100.0, 0.0], 30.0, 400.0).expect("pipe");
    let bore = ops::make_cylinder([500.0, 100.0, -1.0], 25.0, 402.0).expect("bore");
    let pipe = ops::boolean::boolean(pipe, bore, ops::boolean::BooleanOp::Subtract).expect("cut").expect("solid");
    let header = solidcore_step::write::product::Header::default();
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/acis-importer/tests");
    for (file, bodies, binary) in
        [("base-plate.sat", vec![("Base plate", &plate)], false), ("plate-and-pipe.sab", vec![("Base plate", &plate), ("Pipe", &pipe)], true)]
    {
        let step = solidcore_step::write::product::solidcore_bodies(&bodies, &header).expect("STEP");
        std::fs::write(format!("{dir}/{file}"), acis::from_step(&step, binary).expect("ACIS")).expect("write");
    }
}
