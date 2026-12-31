/*****************************************************************************
 *
 * This MobilityDB code is provided under The PostgreSQL License.
 * Copyright (c) 2020-2026, Université libre de Bruxelles and MobilityDB
 * contributors
 *
 * Permission to use, copy, modify, and distribute this software and its
 * documentation for any purpose, without fee, and without a written
 * agreement is hereby granted, provided that the above copyright notice and
 * this paragraph and the following two paragraphs appear in all copies.
 *
 * IN NO EVENT SHALL UNIVERSITE LIBRE DE BRUXELLES BE LIABLE TO ANY PARTY FOR
 * DIRECT, INDIRECT, SPECIAL, INCIDENTAL, OR CONSEQUENTIAL DAMAGES, INCLUDING
 * LOST PROFITS, ARISING OUT OF THE USE OF THIS SOFTWARE AND ITS DOCUMENTATION,
 * EVEN IF UNIVERSITE LIBRE DE BRUXELLES HAS BEEN ADVISED OF THE POSSIBILITY
 * OF SUCH DAMAGE.
 *
 * UNIVERSITE LIBRE DE BRUXELLES SPECIFICALLY DISCLAIMS ANY WARRANTIES,
 * INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY
 * AND FITNESS FOR A PARTICULAR PURPOSE. THE SOFTWARE PROVIDED HEREUNDER IS ON
 * AN "AS IS" BASIS, AND UNIVERSITE LIBRE DE BRUXELLES HAS NO OBLIGATIONS TO
 * PROVIDE MAINTENANCE, SUPPORT, UPDATES, ENHANCEMENTS, OR MODIFICATIONS.
 *
 *****************************************************************************/

//! The class of its name; see the module of the generated layer.
// The documentation of each member is the catalog's prose, and a parameter keeps
// the name of its C function (scalex, scaley, the a to i of an affine matrix).
#![allow(
    clippy::doc_markdown,
    clippy::many_single_char_names,
    clippy::similar_names
)]

use super::STBox;
use crate::ParseError;
use std::{ffi::c_void, hash::Hash, hash::Hasher, ptr};

/// A RaQuet of MEOS: the `Raquet` it owns, released when dropped.
pub struct RaQuet {
    inner: ptr::NonNull<meos_sys::Raquet>,
}

// SAFETY: one block MEOS allocated, with no reference to the thread that made it.
unsafe impl Send for RaQuet {}

impl Drop for RaQuet {
    fn drop(&mut self) {
        unsafe { meos_sys::meos_free(self.inner.as_ptr().cast::<c_void>()) }
    }
}

impl RaQuet {
    /// The `Raquet` the value owns.
    pub fn inner(&self) -> *const meos_sys::Raquet {
        self.inner.as_ptr()
    }

    /// The value owning `inner`, a `Raquet` MEOS allocated.
    ///
    /// # Panics
    /// On a null pointer.
    pub fn from_inner(inner: *mut meos_sys::Raquet) -> Self {
        Self {
            inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }

    /// The value owning `inner`, or `None` where MEOS answers no Raquet.
    pub fn from_nullable(inner: *mut meos_sys::Raquet) -> Option<Self> {
        ptr::NonNull::new(inner).map(|inner| Self { inner })
    }

    methods! {

    /// Return the Well-Known Binary (WKB) representation of a Raquet tile.
    #[doc(alias = "raquet_as_wkb")]
    fn as_binary(&self, variant: impl Into<u8>) -> Vec<u8> = raquet_as_wkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return a Raquet tile as a CoverageJSON grid coverage.
    #[doc(alias = "raquet_as_coveragejson")]
    fn as_coverage_json(&self) -> String = raquet_as_coveragejson(self.inner(), &raw mut size_out) [sized size_out];

    /// Return the ASCII hex-encoded Well-Known Binary (HexWKB) representation of a Raquet tile.
    #[doc(alias = "raquet_as_hexwkb")]
    fn as_hexwkb(&self, variant: impl Into<u8>) -> String = raquet_as_hexwkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return whether the band of a Raquet tile states a nodata value.
    #[doc(alias = "raquet_band_has_nodata_value")]
    fn band_has_no_data_value(&self) -> bool = raquet_band_has_nodata_value(self.inner());

    /// Return in the last argument the nodata value of the band of a Raquet tile.
    #[doc(alias = "raquet_band_nodata_value")]
    fn band_no_data_value(&self) -> Option<f64> = raquet_band_nodata_value(self.inner(), &raw mut result) [found result];

    /// Return the name of the pixel data type of the band of a Raquet tile.
    #[doc(alias = "raquet_band_pixel_type")]
    fn band_pixel_type(&self) -> String = raquet_band_pixel_type(self.inner(), &raw mut size_out) [sized size_out];

    /// Return a Raquet tile from its Well-Known Binary (WKB) representation.
    #[doc(alias = "raquet_from_wkb")]
    fn from_binary(wkb: &[u8]) -> Result<RaQuet, ParseError> = raquet_from_wkb(wkb, wkb.len()) [read];

    /// Return a Raquet tile from its ASCII hex-encoded Well-Known Binary (HexWKB) representation.
    #[doc(alias = "raquet_from_hexwkb")]
    fn from_hexwkb(hexwkb: &str) -> Result<RaQuet, ParseError> = raquet_from_hexwkb(hexwkb) [read hexwkb];

    /// Return the tile of one band of a row of a Raquet file.
    #[doc(alias = "raquet_from_row")]
    fn from_row(block: impl Into<u64>, data: &[u8], metadata: &str, band: impl Into<i32>) -> Result<RaQuet, ParseError> = raquet_from_row(Into::<u64>::into(block), data, data.len(), metadata, Into::<i32>::into(band)) [read metadata];

    /// Return the 64-bit hash of a Raquet tile using a seed.
    #[doc(alias = "raquet_hash_extended")]
    fn hash_extended(&self, seed: impl Into<u64>) -> u64 = raquet_hash_extended(self.inner(), Into::<u64>::into(seed));

    /// Return the height in pixels of a Raquet tile.
    #[doc(alias = "raquet_height")]
    fn height(&self) -> i32 = raquet_height(self.inner());

    /// Return a Raquet tile from its ASCII hex-encoded Well-Known Binary (HexWKB) representation.
    #[doc(alias = "raquet_in")]
    fn in_(str: &str) -> Result<RaQuet, ParseError> = raquet_in(str) [read str];

    /// Construct a Raquet tile from a QUADBIN cell, its dimensions, a pixel type and a row-major packed pixel array.
    #[doc(alias = "raquet_make")]
    fn make(quadbin: impl Into<u64>, width: impl Into<i32>, height: impl Into<i32>, pixtype: &str, nodata: impl Into<f64>, has_nodata: impl Into<bool>, pixels: &[u8]) -> Result<RaQuet, ParseError> = raquet_make(Into::<u64>::into(quadbin), Into::<i32>::into(width), Into::<i32>::into(height), meos!(@call meospixtype_from_string(pixtype)), Into::<f64>::into(nodata), Into::<bool>::into(has_nodata), pixels, pixels.len()) [read];

    /// Return the size in bytes of a Raquet tile.
    #[doc(alias = "raquet_mem_size")]
    fn mem_size(&self) -> i32 = raquet_mem_size(self.inner());

    /// Return the ASCII hex-encoded Well-Known Binary (HexWKB) representation of a Raquet tile.
    #[doc(alias = "raquet_out")]
    fn out(&self) -> String = raquet_out(self.inner(), &raw mut size_out) [sized size_out];

    /// Return a copy of the pixel bytes of a Raquet tile.
    #[doc(alias = "raquet_pixels")]
    fn pixels(&self) -> Vec<u8> = raquet_pixels(self.inner(), &raw mut size_out) [sized size_out];

    /// Return the size in bytes of a single pixel of the given type.
    #[doc(alias = "raquet_pixtype_size")]
    fn pixtype_size(pixtype: &str) -> usize = raquet_pixtype_size(meos!(@call meospixtype_from_string(pixtype)));

    /// Return the QUADBIN cell of a Raquet tile.
    #[doc(alias = "raquet_quadbin")]
    fn quadbin(&self) -> u64 = raquet_quadbin(self.inner());

    /// Return a Raquet tile read from a raster file via GDAL.
    #[doc(alias = "raquet_read")]
    fn read(path: &str, quadbin: impl Into<u64>) -> Option<RaQuet> = raquet_read(path, Into::<u64>::into(quadbin));

    /// Return a Raquet tile decoded from an in-memory raster file via GDAL.
    #[doc(alias = "raquet_read_bytes")]
    fn read_bytes(data: &[u8], quadbin: impl Into<u64>) -> Option<RaQuet> = raquet_read_bytes(data, data.len(), Into::<u64>::into(quadbin));

    /// Return the sort key of a Raquet tile, the bytes whose unsigned byte order is the order of #raquet_cmp and whose byte equality is #raquet_eq.
    #[doc(alias = "raquet_sortkey")]
    fn sortkey(&self) -> Vec<u8> = raquet_sortkey(self.inner(), &raw mut size_out) [sized size_out];

    /// Convert a Raquet tile into a spatiotemporal box.
    #[doc(alias = "raquet_to_stbox")]
    fn to_stbox(&self) -> STBox = raquet_to_stbox(self.inner());

    /// Return the width in pixels of a Raquet tile.
    #[doc(alias = "raquet_width")]
    fn width(&self) -> i32 = raquet_width(self.inner());
    }
}

impl crate::call::FromPtr for RaQuet {
    type C = meos_sys::Raquet;
    fn from_ptr(ptr: *mut meos_sys::Raquet) -> Self {
        Self::from_inner(ptr)
    }
}

impl Clone for RaQuet {
    fn clone(&self) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::raquet_copy(self.inner())) })
    }
}

impl PartialEq for RaQuet {
    fn eq(&self, other: &Self) -> bool {
        unsafe { meos_call!(meos_sys::raquet_eq(self.inner(), other.inner())) }
    }
}

impl Eq for RaQuet {}

impl PartialOrd for RaQuet {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(Ord::cmp(self, other))
    }
}

impl Ord for RaQuet {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { meos_call!(meos_sys::raquet_cmp(self.inner(), other.inner())) }.cmp(&0)
    }
}

impl Hash for RaQuet {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u32(unsafe { meos_call!(meos_sys::raquet_hash(self.inner())) });
    }
}
