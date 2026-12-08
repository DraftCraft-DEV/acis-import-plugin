// Copyright (c) 2026 DraftCraft Engineering Ventures {D.E.V.} and contributors.
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The ACIS importer: opens an ACIS file (`.sat` text or `.sab` binary) as a new design holding
//! its solids as one Import feature. The solids are written as STEP text inside the feature, the
//! way SolidCraft keeps every imported B-rep, so the design reopens without the original file.
//!
//! The translator (`acis`) is shared with the exporter plugin.

// Never crash on a hostile file: no panicking calls outside tests.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable))]

// The WIT is a copy of the host's (see NOTICE).
#[cfg(target_arch = "wasm32")]
mod guest {
    wit_bindgen::generate!({ path: "wit", world: "importer-plugin" });

    use craft::plugin::types::{FieldFailure, PluginError};
    use craft::plugin::{design, source};
    use exports::craft::plugin::importer::Guest;

    use crate::{MAX_FILE_BYTES, convert};

    struct Importer;

    impl Guest for Importer {
        fn import_file(_entry: String, file: source::FileInfo, _options: String) -> Result<String, PluginError> {
            if file.size > MAX_FILE_BYTES as u64 {
                return Err(invalid("file", "the file is larger than 64 MiB"));
            }
            // The path "" is the file being opened.
            let mut bytes = Vec::new();
            while (bytes.len() as u64) < file.size {
                let chunk = source::read("", bytes.len() as u64, 1 << 20)?;
                if chunk.is_empty() {
                    break;
                }
                bytes.extend_from_slice(&chunk);
            }
            let done = convert(&bytes, &file.name).map_err(|e| invalid("file", e))?;
            for chunk in done.design.as_bytes().chunks(1 << 20) {
                design::write(chunk)?;
            }
            Ok(done.report)
        }
    }

    fn invalid(field: &str, reason: impl ToString) -> PluginError {
        PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
    }

    export!(Importer);
}

// Shared with the exporter, whose half (the writer) only the tests use here.
#[path = "../shared/acis/mod.rs"]
#[allow(dead_code, unused_imports, clippy::type_complexity)]
pub(crate) mod acis;

use serde_json::json;

/// The largest file the importer reads. The host gives an importer 128 MiB of memory by default,
/// and the solids take several times the file's size.
pub const MAX_FILE_BYTES: usize = 64 << 20;

/// The design file the host opens, and the report it shows.
#[derive(Debug)]
pub struct Converted {
    /// The design as SolidCraft's JSON design format.
    pub design: String,
    /// What was read: `summary`, `items` (notes) and `details`.
    pub report: String,
}

/// Reads an ACIS file into a design: one Import feature named after the file, holding the
/// file's solids as STEP text in millimetres.
pub fn convert(bytes: &[u8], file_name: &str) -> Result<Converted, String> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err("the file is larger than 64 MiB".into());
    }
    let base = std::path::Path::new(file_name).file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let stem = std::path::Path::new(&base).file_stem().map(|s| s.to_string_lossy().trim().to_string()).unwrap_or_default();
    let name: String = if stem.is_empty() { "ACIS".to_string() } else { stem.chars().take(200).collect() };
    let read = acis::to_step(bytes, &name).map_err(|e| e.0)?;
    let mut items = Vec::new();
    if (read.mm_per_unit - 1.0).abs() > 1e-12 {
        items.push(json!({
            "severity": "info",
            "title": "Scaled to millimetres",
            "subject": "units",
            "message": format!("The file's unit is {} mm; the solids were scaled to millimetres.", fmt(read.mm_per_unit)),
            "code": "acis.units",
        }));
    }
    let design = json!({
        "format": "solidcraft/57", "name": name, "units": "mm", "params": [],
        "features": [{
            "id": 1, "name": name, "suppressed": false, "type": "import",
            "file": base, "step": read.step,
        }],
        "next_id": 2, "next_component_color_index": 0,
    });
    let what = if bytes.starts_with(b"ACIS BinaryFile") || bytes.starts_with(b"ASM BinaryFile") { "binary" } else { "text" };
    let report = json!({
        "summary": format!("{} solid(s) from an ACIS {what} file", read.solids),
        "items": items,
        "details": {"solids": read.solids, "mm_per_unit": read.mm_per_unit},
    });
    Ok(Converted { design: design.to_string(), report: report.to_string() })
}

/// A number as short text: up to six decimals, without trailing zeros.
fn fmt(x: f64) -> String {
    let s = format!("{x:.6}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[cfg(test)]
mod tests;
