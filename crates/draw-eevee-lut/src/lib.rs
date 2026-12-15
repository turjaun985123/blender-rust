//! Isolated data crate for the 3.7 MB EEVEE LUT mirror file, kept out of
//! the draw crate so rustc does not choke on the giant table while the
//! rest of draw is checked (docs/BUILD_LEDGER.md).
#![allow(dead_code, unused_imports, unused_variables, unused_mut,
        non_snake_case, non_camel_case_types, non_upper_case_globals)]

#[path = "../../../source/blender/draw/engines/eevee/eevee_lut_cc.rs"]
pub mod engines__eevee__eevee_lut_cc;
