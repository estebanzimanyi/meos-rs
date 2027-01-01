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

use super::{
    ops, BandStats, FloatSpan, GeomVal, Geometry, PixelAsPoints, RaQuet, STBox, TsTzSpan,
    ValueCount,
};
use crate::{ParseError, TFloat, TGeomPoint};
use std::{ffi::c_void, hash::Hash, hash::Hasher, ptr};

/// A Raster of MEOS: the `Raster` it owns, released when dropped.
pub struct Raster {
    inner: ptr::NonNull<meos_sys::Raster>,
}

// SAFETY: one block MEOS allocated, with no reference to the thread that made it.
unsafe impl Send for Raster {}

impl Drop for Raster {
    fn drop(&mut self) {
        unsafe { meos_sys::meos_free(self.inner.as_ptr().cast::<c_void>()) }
    }
}

impl Raster {
    /// The `Raster` the value owns.
    pub fn inner(&self) -> *const meos_sys::Raster {
        self.inner.as_ptr()
    }

    /// The value owning `inner`, a `Raster` MEOS allocated.
    ///
    /// # Panics
    /// On a null pointer.
    pub fn from_inner(inner: *mut meos_sys::Raster) -> Self {
        Self {
            inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }

    /// The value owning `inner`, or `None` where MEOS answers no Raster.
    pub fn from_nullable(inner: *mut meos_sys::Raster) -> Option<Self> {
        ptr::NonNull::new(inner).map(|inner| Self { inner })
    }

    methods! {

    /// Return true if every value a trajectory reads from a Raquet tile falls inside a float span.
    #[doc(alias = "araster_tile_value")]
    fn a_tile_value(traj: &impl crate::Temporal<Enum = TGeomPoint>, rq: &RaQuet, vspan: &FloatSpan) -> Option<bool> = araster_tile_value(traj.inner(), rq.inner(), vspan.inner()) [no_answer];

    /// Return true if every value a trajectory reads from an array of Raquet tiles falls inside a float span.
    #[doc(alias = "araster_tile_value_array")]
    fn a_tile_value_array(traj: &impl crate::Temporal<Enum = TGeomPoint>, rqarr: &[&RaQuet], vspan: &FloatSpan) -> Option<bool> = araster_tile_value_array(traj.inner(), crate::call::pointers(rqarr.iter().map(|v| v.inner())), rqarr.len(), vspan.inner()) [no_answer];

    /// Return true if every value a trajectory reads from a series of Raquet tiles falls inside a float span.
    #[doc(alias = "araster_tile_value_series")]
    fn a_tile_value_series(traj: &impl crate::Temporal<Enum = TGeomPoint>, rqarr: &[&RaQuet], spans: &[&TsTzSpan], vspan: &FloatSpan) -> Option<bool> = araster_tile_value_series(traj.inner(), crate::call::pointers(rqarr.iter().map(|v| v.inner())), crate::call::copies(spans.iter().map(|v| v.inner())), spans.len(), vspan.inner()) [no_answer];

    /// Return true if every instant of a trajectory that falls inside a raster samples a pixel value inside a float span.
    #[doc(alias = "araster_value")]
    fn a_value(traj: &impl crate::Temporal<Enum = TGeomPoint>, rast: &Raster, band: impl Into<i32>, vspan: &FloatSpan) -> Option<bool> = araster_value(traj.inner(), rast.inner(), Into::<i32>::into(band), vspan.inner()) [no_answer];

    /// Return true if every in-raster-extent instant of a trajectory samples a raster pixel value, read through GDAL, inside a float span.
    #[doc(alias = "araster_value_gdal")]
    fn a_value_gdal(traj: &impl crate::Temporal<Enum = TGeomPoint>, path: &str, band: impl Into<i32>, vspan: &FloatSpan) -> Option<bool> = araster_value_gdal(traj.inner(), path, Into::<i32>::into(band), vspan.inner()) [no_answer];

    /// Return true if every value a trajectory reads from a raster series falls inside a float span.
    #[doc(alias = "araster_value_series")]
    fn a_value_series(traj: &impl crate::Temporal<Enum = TGeomPoint>, rasts: &[&Raster], spans: &[&TsTzSpan], band: impl Into<i32>, vspan: &FloatSpan) -> Option<bool> = araster_value_series(traj.inner(), crate::call::pointers(rasts.iter().map(|v| v.inner())), crate::call::copies(spans.iter().map(|v| v.inner())), spans.len(), Into::<i32>::into(band), vspan.inner()) [no_answer];

    /// Return a raster with a band added, each of its pixels holding a value, as PostGIS's `ST_AddBand`.
    #[doc(alias = "raster_add_band")]
    fn add_band(&self, index: impl Into<i32>, pixeltype: &str, initialvalue: impl Into<f64>, nodataval: impl Into<f64>, has_nodata: impl Into<bool>) -> Option<Raster> = raster_add_band(self.inner(), Into::<i32>::into(index), pixeltype, Into::<f64>::into(initialvalue), Into::<f64>::into(nodataval), Into::<bool>::into(has_nodata));

    /// Return a raster with a copy of the band of another raster added, as PostGIS's `ST_AddBand`.
    #[doc(alias = "raster_add_band_raster")]
    fn add_band_raster(&self, fromrast: &Raster, fromband: impl Into<i32>, toindex: impl Into<i32>) -> Option<Raster> = raster_add_band_raster(self.inner(), fromrast.inner(), Into::<i32>::into(fromband), Into::<i32>::into(toindex));

    /// Return true if every value a trajectory reads from a Raquet tile falls inside a float span.
    ///
    /// The readable name of `a_tile_value`.
    #[doc(alias = "araster_tile_value")]
    fn always_tile_value(traj: &impl crate::Temporal<Enum = TGeomPoint>, rq: &RaQuet, vspan: &FloatSpan) -> Option<bool> = araster_tile_value(traj.inner(), rq.inner(), vspan.inner()) [no_answer];

    /// Return true if every value a trajectory reads from an array of Raquet tiles falls inside a float span.
    ///
    /// The readable name of `a_tile_value_array`.
    #[doc(alias = "araster_tile_value_array")]
    fn always_tile_value_array(traj: &impl crate::Temporal<Enum = TGeomPoint>, rqarr: &[&RaQuet], vspan: &FloatSpan) -> Option<bool> = araster_tile_value_array(traj.inner(), crate::call::pointers(rqarr.iter().map(|v| v.inner())), rqarr.len(), vspan.inner()) [no_answer];

    /// Return true if every value a trajectory reads from a series of Raquet tiles falls inside a float span.
    ///
    /// The readable name of `a_tile_value_series`.
    #[doc(alias = "araster_tile_value_series")]
    fn always_tile_value_series(traj: &impl crate::Temporal<Enum = TGeomPoint>, rqarr: &[&RaQuet], spans: &[&TsTzSpan], vspan: &FloatSpan) -> Option<bool> = araster_tile_value_series(traj.inner(), crate::call::pointers(rqarr.iter().map(|v| v.inner())), crate::call::copies(spans.iter().map(|v| v.inner())), spans.len(), vspan.inner()) [no_answer];

    /// Return true if every instant of a trajectory that falls inside a raster samples a pixel value inside a float span.
    ///
    /// The readable name of `a_value`.
    #[doc(alias = "araster_value")]
    fn always_value(traj: &impl crate::Temporal<Enum = TGeomPoint>, rast: &Raster, band: impl Into<i32>, vspan: &FloatSpan) -> Option<bool> = araster_value(traj.inner(), rast.inner(), Into::<i32>::into(band), vspan.inner()) [no_answer];

    /// Return true if every in-raster-extent instant of a trajectory samples a raster pixel value, read through GDAL, inside a float span.
    ///
    /// The readable name of `a_value_gdal`.
    #[doc(alias = "araster_value_gdal")]
    fn always_value_gdal(traj: &impl crate::Temporal<Enum = TGeomPoint>, path: &str, band: impl Into<i32>, vspan: &FloatSpan) -> Option<bool> = araster_value_gdal(traj.inner(), path, Into::<i32>::into(band), vspan.inner()) [no_answer];

    /// Return true if every value a trajectory reads from a raster series falls inside a float span.
    ///
    /// The readable name of `a_value_series`.
    #[doc(alias = "araster_value_series")]
    fn always_value_series(traj: &impl crate::Temporal<Enum = TGeomPoint>, rasts: &[&Raster], spans: &[&TsTzSpan], band: impl Into<i32>, vspan: &FloatSpan) -> Option<bool> = araster_value_series(traj.inner(), crate::call::pointers(rasts.iter().map(|v| v.inner())), crate::call::copies(spans.iter().map(|v| v.inner())), spans.len(), Into::<i32>::into(band), vspan.inner()) [no_answer];

    /// Return the Well-Known Binary (WKB) representation of a raster.
    #[doc(alias = "raster_as_wkb")]
    fn as_binary(&self, variant: impl Into<u8>) -> Vec<u8> = raster_as_wkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return a raster as a CoverageJSON grid coverage.
    #[doc(alias = "raster_as_coveragejson")]
    fn as_coverage_json(&self) -> String = raster_as_coveragejson(self.inner(), &raw mut size_out) [sized size_out];

    /// Return a raster written in a format of GDAL.
    #[doc(alias = "raster_as_gdal")]
    fn as_gdal(&self, format: &str, options: &[Option<&str>], srid: impl Into<i32>) -> Vec<u8> = raster_as_gdal(self.inner(), format, options, options.len(), Into::<i32>::into(srid), &raw mut size_out) [sized size_out];

    /// Return the ASCII hex-encoded Well-Known Binary (HexWKB) representation of a raster.
    #[doc(alias = "raster_as_hexwkb")]
    fn as_hexwkb(&self, variant: impl Into<u8>) -> String = raster_as_hexwkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return a raster written as a JPEG image.
    #[doc(alias = "raster_as_jpeg")]
    fn as_jpeg(&self, options: &[Option<&str>]) -> Vec<u8> = raster_as_jpeg(self.inner(), options, options.len(), &raw mut size_out) [sized size_out];

    /// Return a raster written as a PNG image.
    #[doc(alias = "raster_as_png")]
    fn as_png(&self, options: &[Option<&str>]) -> Vec<u8> = raster_as_png(self.inner(), options, options.len(), &raw mut size_out) [sized size_out];

    /// Return a raster written as a GeoTIFF.
    #[doc(alias = "raster_as_tiff")]
    fn as_tiff(&self, options: &[Option<&str>], srid: impl Into<i32>) -> Vec<u8> = raster_as_tiff(self.inner(), options, options.len(), Into::<i32>::into(srid), &raw mut size_out) [sized size_out];

    /// Return the instants of a trajectory where the sampled raster pixel value falls inside a float span.
    #[doc(alias = "raster_at_value")]
    fn at_value(traj: &impl crate::Temporal<Enum = TGeomPoint>, rast: &Raster, band: impl Into<i32>, vspan: &FloatSpan) -> Option<TGeomPoint> = raster_at_value(traj.inner(), rast.inner(), Into::<i32>::into(band), vspan.inner());

    /// Return the instants of a trajectory where the raster pixel value, read through GDAL, falls inside a float span.
    #[doc(alias = "raster_at_value_gdal")]
    fn at_value_gdal(traj: &impl crate::Temporal<Enum = TGeomPoint>, path: &str, band: impl Into<i32>, vspan: &FloatSpan) -> Option<TGeomPoint> = raster_at_value_gdal(traj.inner(), path, Into::<i32>::into(band), vspan.inner());

    /// Return a trajectory restricted to the times where the value it reads from a raster series falls inside a float span.
    #[doc(alias = "raster_at_value_series")]
    fn at_value_series(traj: &impl crate::Temporal<Enum = TGeomPoint>, rasts: &[&Raster], spans: &[&TsTzSpan], band: impl Into<i32>, vspan: &FloatSpan) -> Option<TGeomPoint> = raster_at_value_series(traj.inner(), crate::call::pointers(rasts.iter().map(|v| v.inner())), crate::call::copies(spans.iter().map(|v| v.inner())), spans.len(), Into::<i32>::into(band), vspan.inner());

    /// Return whether a raster band states a nodata value.
    #[doc(alias = "raster_band_has_nodata_value")]
    fn band_has_no_data_value(&self, band: impl Into<i32>) -> bool = raster_band_has_nodata_value(self.inner(), Into::<i32>::into(band));

    /// Return in the last argument the nodata value of a raster band.
    #[doc(alias = "raster_band_nodata_value")]
    fn band_no_data_value(&self, band: impl Into<i32>) -> Option<f64> = raster_band_nodata_value(self.inner(), Into::<i32>::into(band), &raw mut result) [found result];

    /// Return the name of the pixel data type of a raster band.
    #[doc(alias = "raster_band_pixel_type")]
    fn band_pixel_type(&self, band: impl Into<i32>) -> String = raster_band_pixel_type(self.inner(), Into::<i32>::into(band), &raw mut size_out) [sized size_out];

    /// Return the bytes of the pixels of a raster band.
    #[doc(alias = "raster_band_pixels")]
    fn band_pixels(&self, band: impl Into<i32>) -> Vec<u8> = raster_band_pixels(self.inner(), Into::<i32>::into(band), &raw mut size_out) [sized size_out];

    /// Return a raster keeping the pixels of another that a geometry covers.
    #[doc(alias = "raster_clip")]
    fn clip(&self, bands: &[i32], gs: &Geometry, nodata: &[f64], crop: impl Into<bool>, touched: impl Into<bool>) -> Option<Raster> = raster_clip(self.inner(), bands, bands.len(), gs.inner(), nodata, nodata.len(), Into::<bool>::into(crop), Into::<bool>::into(touched));

    /// Return the polygons of a raster band, one for each group of pixels carrying the same value.
    #[doc(alias = "raster_dump_as_polygons")]
    fn dump_as_polygons(&self, band: impl Into<i32>, exclude_nodata: impl Into<bool>) -> Vec<GeomVal> = raster_dump_as_polygons(self.inner(), Into::<i32>::into(band), Into::<bool>::into(exclude_nodata), &raw mut count) [rows count geomval_arr_free(count) row => GeomVal { geom: crate::call::read_geometry(row.geom), val: row.val }];

    /// Return the values of a raster band.
    #[doc(alias = "raster_dump_values")]
    fn dump_values(&self, band: impl Into<i32>, exclude_nodata: impl Into<bool>) -> Vec<Option<f64>> = raster_dump_values(self.inner(), Into::<i32>::into(band), Into::<bool>::into(exclude_nodata), &raw mut nodata, &raw mut count) [flagged count nodata];

    /// Return true if a trajectory ever reads a value inside a float span from a Raquet tile.
    #[doc(alias = "eraster_tile_value")]
    fn e_tile_value(traj: &impl crate::Temporal<Enum = TGeomPoint>, rq: &RaQuet, vspan: &FloatSpan) -> Option<bool> = eraster_tile_value(traj.inner(), rq.inner(), vspan.inner()) [no_answer];

    /// Return true if a trajectory ever reads a value inside a float span from an array of Raquet tiles.
    #[doc(alias = "eraster_tile_value_array")]
    fn e_tile_value_array(traj: &impl crate::Temporal<Enum = TGeomPoint>, rqarr: &[&RaQuet], vspan: &FloatSpan) -> Option<bool> = eraster_tile_value_array(traj.inner(), crate::call::pointers(rqarr.iter().map(|v| v.inner())), rqarr.len(), vspan.inner()) [no_answer];

    /// Return true if the value a trajectory reads from a series of Raquet tiles ever falls inside a float span.
    #[doc(alias = "eraster_tile_value_series")]
    fn e_tile_value_series(traj: &impl crate::Temporal<Enum = TGeomPoint>, rqarr: &[&RaQuet], spans: &[&TsTzSpan], vspan: &FloatSpan) -> Option<bool> = eraster_tile_value_series(traj.inner(), crate::call::pointers(rqarr.iter().map(|v| v.inner())), crate::call::copies(spans.iter().map(|v| v.inner())), spans.len(), vspan.inner()) [no_answer];

    /// Return true if a trajectory ever samples a raster pixel value inside a float span.
    #[doc(alias = "eraster_value")]
    fn e_value(traj: &impl crate::Temporal<Enum = TGeomPoint>, rast: &Raster, band: impl Into<i32>, vspan: &FloatSpan) -> Option<bool> = eraster_value(traj.inner(), rast.inner(), Into::<i32>::into(band), vspan.inner()) [no_answer];

    /// Return true if a trajectory ever samples a raster pixel value, read through GDAL, inside a float span.
    #[doc(alias = "eraster_value_gdal")]
    fn e_value_gdal(traj: &impl crate::Temporal<Enum = TGeomPoint>, path: &str, band: impl Into<i32>, vspan: &FloatSpan) -> Option<bool> = eraster_value_gdal(traj.inner(), path, Into::<i32>::into(band), vspan.inner()) [no_answer];

    /// Return true if the value a trajectory reads from a raster series ever falls inside a float span.
    #[doc(alias = "eraster_value_series")]
    fn e_value_series(traj: &impl crate::Temporal<Enum = TGeomPoint>, rasts: &[&Raster], spans: &[&TsTzSpan], band: impl Into<i32>, vspan: &FloatSpan) -> Option<bool> = eraster_value_series(traj.inner(), crate::call::pointers(rasts.iter().map(|v| v.inner())), crate::call::copies(spans.iter().map(|v| v.inner())), spans.len(), Into::<i32>::into(band), vspan.inner()) [no_answer];

    /// Return true if a trajectory ever reads a value inside a float span from a Raquet tile.
    ///
    /// The readable name of `e_tile_value`.
    #[doc(alias = "eraster_tile_value")]
    fn ever_tile_value(traj: &impl crate::Temporal<Enum = TGeomPoint>, rq: &RaQuet, vspan: &FloatSpan) -> Option<bool> = eraster_tile_value(traj.inner(), rq.inner(), vspan.inner()) [no_answer];

    /// Return true if a trajectory ever reads a value inside a float span from an array of Raquet tiles.
    ///
    /// The readable name of `e_tile_value_array`.
    #[doc(alias = "eraster_tile_value_array")]
    fn ever_tile_value_array(traj: &impl crate::Temporal<Enum = TGeomPoint>, rqarr: &[&RaQuet], vspan: &FloatSpan) -> Option<bool> = eraster_tile_value_array(traj.inner(), crate::call::pointers(rqarr.iter().map(|v| v.inner())), rqarr.len(), vspan.inner()) [no_answer];

    /// Return true if the value a trajectory reads from a series of Raquet tiles ever falls inside a float span.
    ///
    /// The readable name of `e_tile_value_series`.
    #[doc(alias = "eraster_tile_value_series")]
    fn ever_tile_value_series(traj: &impl crate::Temporal<Enum = TGeomPoint>, rqarr: &[&RaQuet], spans: &[&TsTzSpan], vspan: &FloatSpan) -> Option<bool> = eraster_tile_value_series(traj.inner(), crate::call::pointers(rqarr.iter().map(|v| v.inner())), crate::call::copies(spans.iter().map(|v| v.inner())), spans.len(), vspan.inner()) [no_answer];

    /// Return true if a trajectory ever samples a raster pixel value inside a float span.
    ///
    /// The readable name of `e_value`.
    #[doc(alias = "eraster_value")]
    fn ever_value(traj: &impl crate::Temporal<Enum = TGeomPoint>, rast: &Raster, band: impl Into<i32>, vspan: &FloatSpan) -> Option<bool> = eraster_value(traj.inner(), rast.inner(), Into::<i32>::into(band), vspan.inner()) [no_answer];

    /// Return true if a trajectory ever samples a raster pixel value, read through GDAL, inside a float span.
    ///
    /// The readable name of `e_value_gdal`.
    #[doc(alias = "eraster_value_gdal")]
    fn ever_value_gdal(traj: &impl crate::Temporal<Enum = TGeomPoint>, path: &str, band: impl Into<i32>, vspan: &FloatSpan) -> Option<bool> = eraster_value_gdal(traj.inner(), path, Into::<i32>::into(band), vspan.inner()) [no_answer];

    /// Return true if the value a trajectory reads from a raster series ever falls inside a float span.
    ///
    /// The readable name of `e_value_series`.
    #[doc(alias = "eraster_value_series")]
    fn ever_value_series(traj: &impl crate::Temporal<Enum = TGeomPoint>, rasts: &[&Raster], spans: &[&TsTzSpan], band: impl Into<i32>, vspan: &FloatSpan) -> Option<bool> = eraster_value_series(traj.inner(), crate::call::pointers(rasts.iter().map(|v| v.inner())), crate::call::copies(spans.iter().map(|v| v.inner())), spans.len(), Into::<i32>::into(band), vspan.inner()) [no_answer];

    /// Return a raster from its Well-Known Binary (WKB) representation.
    #[doc(alias = "raster_from_wkb")]
    fn from_binary(wkb: &[u8]) -> Result<Raster, ParseError> = raster_from_wkb(wkb, wkb.len()) [read];

    /// Return a raster read from the bytes of a file in a format of GDAL.
    #[doc(alias = "raster_from_gdal")]
    fn from_gdal(data: &[u8], srid: impl Into<i32>) -> Result<Raster, ParseError> = raster_from_gdal(data, data.len(), Into::<i32>::into(srid)) [read];

    /// Return a raster from its ASCII hex-encoded Well-Known Binary (HexWKB) representation.
    #[doc(alias = "raster_from_hexwkb")]
    fn from_hexwkb(hexwkb: &str) -> Result<Raster, ParseError> = raster_from_hexwkb(hexwkb) [read hexwkb];

    /// Return the 64-bit hash of a raster using a seed.
    #[doc(alias = "raster_hash_extended")]
    fn hash_extended(&self, seed: impl Into<u64>) -> u64 = raster_hash_extended(self.inner(), Into::<u64>::into(seed));

    /// Return the height in pixels of a raster.
    #[doc(alias = "raster_height")]
    fn height(&self) -> i32 = raster_height(self.inner());

    /// Return a raster of one band from the bytes of its pixels and its georeferencing.
    #[doc(alias = "raster_make")]
    #[allow(clippy::too_many_arguments)]
    fn make(width: impl Into<i32>, height: impl Into<i32>, upperleftx: impl Into<f64>, upperlefty: impl Into<f64>, scalex: impl Into<f64>, scaley: impl Into<f64>, skewx: impl Into<f64>, skewy: impl Into<f64>, srid: impl Into<i32>, pixeltype: &str, nodataval: impl Into<f64>, has_nodata: impl Into<bool>, pixels: &[u8]) -> Result<Raster, ParseError> = raster_make(Into::<i32>::into(width), Into::<i32>::into(height), Into::<f64>::into(upperleftx), Into::<f64>::into(upperlefty), Into::<f64>::into(scalex), Into::<f64>::into(scaley), Into::<f64>::into(skewx), Into::<f64>::into(skewy), Into::<i32>::into(srid), pixeltype, Into::<f64>::into(nodataval), Into::<bool>::into(has_nodata), pixels, pixels.len()) [read pixeltype];

    /// Return a raster with no band, as PostGIS's `ST_MakeEmptyRaster`.
    #[doc(alias = "raster_make_empty")]
    #[allow(clippy::too_many_arguments)]
    fn make_empty(width: impl Into<i32>, height: impl Into<i32>, upperleftx: impl Into<f64>, upperlefty: impl Into<f64>, scalex: impl Into<f64>, scaley: impl Into<f64>, skewx: impl Into<f64>, skewy: impl Into<f64>, srid: impl Into<i32>) -> Option<Raster> = raster_make_empty(Into::<i32>::into(width), Into::<i32>::into(height), Into::<f64>::into(upperleftx), Into::<f64>::into(upperlefty), Into::<f64>::into(scalex), Into::<f64>::into(scaley), Into::<f64>::into(skewx), Into::<f64>::into(skewy), Into::<i32>::into(srid));

    /// Return a statistic of the neighbourhood of each pixel of a band.
    #[doc(alias = "raster_map_algebra")]
    #[allow(clippy::too_many_arguments)]
    fn map_algebra(&self, band: impl Into<i32>, stat: &str, pixeltype: Option<&str>, extenttype: Option<&str>, customextent: &Raster, distancex: impl Into<i32>, distancey: impl Into<i32>) -> Option<Raster> = raster_map_algebra(self.inner(), Into::<i32>::into(band), stat, pixeltype, extenttype, customextent.inner(), Into::<i32>::into(distancex), Into::<i32>::into(distancey));

    /// Return the size in bytes of a raster.
    #[doc(alias = "raster_mem_size")]
    fn mem_size(&self) -> i32 = raster_mem_size(self.inner());

    /// Return the instants of a trajectory where the sampled raster pixel value falls outside a float span.
    #[doc(alias = "raster_minus_value")]
    fn minus_value(traj: &impl crate::Temporal<Enum = TGeomPoint>, rast: &Raster, band: impl Into<i32>, vspan: &FloatSpan) -> Option<TGeomPoint> = raster_minus_value(traj.inner(), rast.inner(), Into::<i32>::into(band), vspan.inner());

    /// Return the instants of a trajectory where the raster pixel value, read through GDAL, falls outside a float span.
    #[doc(alias = "raster_minus_value_gdal")]
    fn minus_value_gdal(traj: &impl crate::Temporal<Enum = TGeomPoint>, path: &str, band: impl Into<i32>, vspan: &FloatSpan) -> Option<TGeomPoint> = raster_minus_value_gdal(traj.inner(), path, Into::<i32>::into(band), vspan.inner());

    /// Return a trajectory restricted to the times where the value it reads from a raster series falls outside a float span.
    #[doc(alias = "raster_minus_value_series")]
    fn minus_value_series(traj: &impl crate::Temporal<Enum = TGeomPoint>, rasts: &[&Raster], spans: &[&TsTzSpan], band: impl Into<i32>, vspan: &FloatSpan) -> Option<TGeomPoint> = raster_minus_value_series(traj.inner(), crate::call::pointers(rasts.iter().map(|v| v.inner())), crate::call::copies(spans.iter().map(|v| v.inner())), spans.len(), Into::<i32>::into(band), vspan.inner());

    /// Return why two rasters do not lie on the same grid.
    #[doc(alias = "raster_not_same_alignment_reason")]
    fn not_same_alignment_reason(&self, rast2: &Raster) -> String = raster_not_same_alignment_reason(self.inner(), rast2.inner(), &raw mut size_out) [sized size_out];

    /// Return the number of bands of a raster.
    #[doc(alias = "raster_num_bands")]
    fn num_bands(&self) -> i32 = raster_num_bands(self.inner());

    /// Return the pixels of a raster band as points.
    #[doc(alias = "raster_pixel_as_points")]
    fn pixel_as_points(&self, band: impl Into<i32>, exclude_nodata: impl Into<bool>) -> Vec<PixelAsPoints> = raster_pixel_as_points(self.inner(), Into::<i32>::into(band), Into::<bool>::into(exclude_nodata), &raw mut count) [rows count pixel_arr_free(count) row => PixelAsPoints { geom: crate::call::read_geometry(row.geom), val: row.value, x: row.x, y: row.y }];

    /// Return a raster whose band states the classes an expression maps its values onto.
    #[doc(alias = "raster_reclass")]
    fn reclass(&self, band: impl Into<i32>, expr: &str, pixeltype: &str, has_nodata: impl Into<bool>, nodataval: impl Into<f64>) -> Option<Raster> = raster_reclass(self.inner(), Into::<i32>::into(band), expr, pixeltype, Into::<bool>::into(has_nodata), Into::<f64>::into(nodataval));

    /// Return a raster resampled to another pixel size.
    #[doc(alias = "raster_rescale")]
    fn rescale(&self, scale_x: impl Into<f64>, scale_y: impl Into<f64>, algorithm: &str, max_err: impl Into<f64>) -> Option<Raster> = raster_rescale(self.inner(), Into::<f64>::into(scale_x), Into::<f64>::into(scale_y), algorithm, Into::<f64>::into(max_err));

    /// Return true if two rasters lie on the same grid.
    #[doc(alias = "raster_same_alignment")]
    fn same_alignment(&self, rast2: &Raster) -> bool = raster_same_alignment(self.inner(), rast2.inner());

    /// Return the pixel width of a raster, that is, the X component of its scale.
    #[doc(alias = "raster_scale_x")]
    fn scale_x(&self) -> f64 = raster_scale_x(self.inner());

    /// Return the pixel height of a raster, that is, the Y component of its scale.
    #[doc(alias = "raster_scale_y")]
    fn scale_y(&self) -> f64 = raster_scale_y(self.inner());

    /// Return a raster whose band takes the values of an array over a block of pixels, as PostGIS's `ST_SetValues`.
    #[doc(alias = "raster_set_values")]
    fn set_values(&self, band: impl Into<i32>, x: impl Into<i32>, y: impl Into<i32>, values: &[&[Option<f64>]], noset: &[&[Option<bool>]], keepnodata: impl Into<bool>) -> Option<Raster> = raster_set_values(self.inner(), Into::<i32>::into(band), Into::<i32>::into(x), Into::<i32>::into(y), crate::call::block_columns(values), crate::call::block_rows(values), crate::call::block_values(values, Default::default()), crate::call::block_absent(values), crate::call::block_values(noset, false), crate::call::block_columns(noset), crate::call::block_rows(noset), crate::call::block_count(values), Into::<bool>::into(keepnodata));

    /// Return the X component of the skew of a raster.
    #[doc(alias = "raster_skew_x")]
    fn skew_x(&self) -> f64 = raster_skew_x(self.inner());

    /// Return the Y component of the skew of a raster.
    #[doc(alias = "raster_skew_y")]
    fn skew_y(&self) -> f64 = raster_skew_y(self.inner());

    /// Return the slope of a raster band, pixel by pixel.
    #[doc(alias = "raster_slope")]
    fn slope(&self, band: impl Into<i32>, customextent: &Raster, pixeltype: &str, units: &str, scale: impl Into<f64>, interpolate_nodata: impl Into<bool>) -> Option<Raster> = raster_slope(self.inner(), Into::<i32>::into(band), customextent.inner(), pixeltype, units, Into::<f64>::into(scale), Into::<bool>::into(interpolate_nodata));

    /// Return the spatial reference system identifier of a raster.
    #[doc(alias = "raster_srid")]
    fn srid(&self) -> i32 = raster_srid(self.inner());

    /// Return what the pixels of a raster band amount to.
    #[doc(alias = "raster_summary_stats")]
    fn summary_stats(&self, band: impl Into<i32>, exclude_nodata: impl Into<bool>) -> BandStats = raster_summary_stats(self.inner(), Into::<i32>::into(band), Into::<bool>::into(exclude_nodata));

    /// Return a trajectory restricted to the times where the value it reads from a Raquet tile falls inside a float span.
    #[doc(alias = "raster_tile_at_value")]
    fn tile_at_value(traj: &impl crate::Temporal<Enum = TGeomPoint>, rq: &RaQuet, vspan: &FloatSpan) -> Option<TGeomPoint> = raster_tile_at_value(traj.inner(), rq.inner(), vspan.inner());

    /// Return a trajectory restricted to the times where the value it reads from an array of Raquet tiles falls inside a float span.
    #[doc(alias = "raster_tile_at_value_array")]
    fn tile_at_value_array(traj: &impl crate::Temporal<Enum = TGeomPoint>, rqarr: &[&RaQuet], vspan: &FloatSpan) -> Option<TGeomPoint> = raster_tile_at_value_array(traj.inner(), crate::call::pointers(rqarr.iter().map(|v| v.inner())), rqarr.len(), vspan.inner());

    /// Return a trajectory restricted to the times where the value it reads from a series of Raquet tiles falls inside a float span.
    #[doc(alias = "raster_tile_at_value_series")]
    fn tile_at_value_series(traj: &impl crate::Temporal<Enum = TGeomPoint>, rqarr: &[&RaQuet], spans: &[&TsTzSpan], vspan: &FloatSpan) -> Option<TGeomPoint> = raster_tile_at_value_series(traj.inner(), crate::call::pointers(rqarr.iter().map(|v| v.inner())), crate::call::copies(spans.iter().map(|v| v.inner())), spans.len(), vspan.inner());

    /// Return a trajectory restricted to the times where the value it reads from a Raquet tile falls outside a float span.
    #[doc(alias = "raster_tile_minus_value")]
    fn tile_minus_value(traj: &impl crate::Temporal<Enum = TGeomPoint>, rq: &RaQuet, vspan: &FloatSpan) -> Option<TGeomPoint> = raster_tile_minus_value(traj.inner(), rq.inner(), vspan.inner());

    /// Return a trajectory restricted to the times where the value it reads from an array of Raquet tiles falls outside a float span.
    #[doc(alias = "raster_tile_minus_value_array")]
    fn tile_minus_value_array(traj: &impl crate::Temporal<Enum = TGeomPoint>, rqarr: &[&RaQuet], vspan: &FloatSpan) -> Option<TGeomPoint> = raster_tile_minus_value_array(traj.inner(), crate::call::pointers(rqarr.iter().map(|v| v.inner())), rqarr.len(), vspan.inner());

    /// Return a trajectory restricted to the times where the value it reads from a series of Raquet tiles falls outside a float span.
    #[doc(alias = "raster_tile_minus_value_series")]
    fn tile_minus_value_series(traj: &impl crate::Temporal<Enum = TGeomPoint>, rqarr: &[&RaQuet], spans: &[&TsTzSpan], vspan: &FloatSpan) -> Option<TGeomPoint> = raster_tile_minus_value_series(traj.inner(), crate::call::pointers(rqarr.iter().map(|v| v.inner())), crate::call::copies(spans.iter().map(|v| v.inner())), spans.len(), vspan.inner());

    /// Return the values of a Raquet tile read along a trajectory.
    #[doc(alias = "raster_tile_value")]
    fn tile_value(traj: &impl crate::Temporal<Enum = TGeomPoint>, rq: &RaQuet) -> Option<TFloat> = raster_tile_value(traj.inner(), rq.inner());

    /// Return the values of an array of Raquet tiles read along a trajectory.
    #[doc(alias = "raster_tile_value_array")]
    fn tile_value_array(traj: &impl crate::Temporal<Enum = TGeomPoint>, rqarr: &[&RaQuet]) -> Option<TFloat> = raster_tile_value_array(traj.inner(), crate::call::pointers(rqarr.iter().map(|v| v.inner())), rqarr.len());

    /// Sample a Raquet raster chip along a tgeompoint trajectory.
    #[doc(alias = "raster_tile_value_quadbin")]
    #[allow(clippy::too_many_arguments)]
    fn tile_value_quadbin(traj: &impl crate::Temporal<Enum = TGeomPoint>, pixels: &[u8], width: impl Into<i32>, height: impl Into<i32>, quadbin: impl Into<u64>, pixtype: &str, nodata: impl Into<f64>, has_nodata: impl Into<bool>) -> Option<TFloat> = raster_tile_value_quadbin(traj.inner(), pixels, pixels.len(), Into::<i32>::into(width), Into::<i32>::into(height), Into::<u64>::into(quadbin), meos!(@call meospixtype_from_string(pixtype)), Into::<f64>::into(nodata), Into::<bool>::into(has_nodata));

    /// Return the values a trajectory reads from a series of Raquet tiles.
    #[doc(alias = "raster_tile_value_series")]
    fn tile_value_series(traj: &impl crate::Temporal<Enum = TGeomPoint>, rqarr: &[&RaQuet], spans: &[&TsTzSpan]) -> Option<TFloat> = raster_tile_value_series(traj.inner(), crate::call::pointers(rqarr.iter().map(|v| v.inner())), crate::call::copies(spans.iter().map(|v| v.inner())), spans.len());

    /// Convert a raster into a spatiotemporal box.
    #[doc(alias = "raster_to_stbox")]
    fn to_stbox(&self) -> STBox = raster_to_stbox(self.inner());

    /// Return the topographic position index of a raster band.
    #[doc(alias = "raster_tpi")]
    fn tpi(&self, band: impl Into<i32>, customextent: &Raster, pixeltype: &str, interpolate_nodata: impl Into<bool>) -> Option<Raster> = raster_tpi(self.inner(), Into::<i32>::into(band), customextent.inner(), pixeltype, Into::<bool>::into(interpolate_nodata));

    /// Return a raster stated in another spatial reference system.
    #[doc(alias = "raster_transform")]
    fn transform(&self, srid: impl Into<i32>, algorithm: &str, max_err: impl Into<f64>, scale_x: impl Into<f64>, scale_y: impl Into<f64>) -> Option<Raster> = raster_transform(self.inner(), Into::<i32>::into(srid), algorithm, Into::<f64>::into(max_err), Into::<f64>::into(scale_x), Into::<f64>::into(scale_y));

    /// Return a raster stated in another spatial reference system through a coordinate operation.
    #[doc(alias = "raster_transform_pipeline")]
    #[allow(clippy::too_many_arguments)]
    fn transform_pipeline(&self, pipelinestr: &str, srid: impl Into<i32>, is_forward: impl Into<bool>, algorithm: &str, max_err: impl Into<f64>, scale_x: impl Into<f64>, scale_y: impl Into<f64>) -> Option<Raster> = raster_transform_pipeline(self.inner(), pipelinestr, Into::<i32>::into(srid), Into::<bool>::into(is_forward), algorithm, Into::<f64>::into(max_err), Into::<f64>::into(scale_x), Into::<f64>::into(scale_y));

    /// Return a raster stated on the grid of another raster.
    #[doc(alias = "raster_transform_raster")]
    fn transform_raster(&self, alignto: &Raster, algorithm: &str, max_err: impl Into<f64>) -> Option<Raster> = raster_transform_raster(self.inner(), alignto.inner(), algorithm, Into::<f64>::into(max_err));

    /// Return the terrain ruggedness index of a raster band, pixel by pixel.
    #[doc(alias = "raster_tri")]
    fn tri(&self, band: impl Into<i32>, customextent: &Raster, pixeltype: &str, interpolate_nodata: impl Into<bool>) -> Option<Raster> = raster_tri(self.inner(), Into::<i32>::into(band), customextent.inner(), pixeltype, Into::<bool>::into(interpolate_nodata));

    /// Return the X coordinate of the upper left corner of a raster.
    #[doc(alias = "raster_upper_left_x")]
    fn upper_left_x(&self) -> f64 = raster_upper_left_x(self.inner());

    /// Return the Y coordinate of the upper left corner of a raster.
    #[doc(alias = "raster_upper_left_y")]
    fn upper_left_y(&self) -> f64 = raster_upper_left_y(self.inner());

    /// Return the values of a raster band read along a trajectory.
    #[doc(alias = "raster_value")]
    fn value(traj: &impl crate::Temporal<Enum = TGeomPoint>, rast: &Raster, band: impl Into<i32>, exclude_nodata: impl Into<bool>, resample: &str) -> Option<TFloat> = raster_value(traj.inner(), rast.inner(), Into::<i32>::into(band), Into::<bool>::into(exclude_nodata), resample);

    /// Return the number of pixels of a raster band holding each value.
    #[doc(alias = "raster_value_count")]
    fn value_count(&self, band: impl Into<i32>, exclude_nodata: impl Into<bool>, searchvalues: &[f64], roundto: impl Into<f64>) -> Vec<ValueCount> = raster_value_count(self.inner(), Into::<i32>::into(band), Into::<bool>::into(exclude_nodata), searchvalues, searchvalues.len(), Into::<f64>::into(roundto), &raw mut count) [rows count meos_free() row => ValueCount { value: row.value, count: row.count }];

    /// Return the values of a raster band read along a trajectory, reading the raster through GDAL.
    #[doc(alias = "raster_value_gdal")]
    fn value_gdal(traj: &impl crate::Temporal<Enum = TGeomPoint>, path: &str, band: impl Into<i32>) -> Option<TFloat> = raster_value_gdal(traj.inner(), path, Into::<i32>::into(band));

    /// Return the values a trajectory reads from a raster series.
    #[doc(alias = "raster_value_series")]
    fn value_series(traj: &impl crate::Temporal<Enum = TGeomPoint>, rasts: &[&Raster], spans: &[&TsTzSpan], band: impl Into<i32>) -> Option<TFloat> = raster_value_series(traj.inner(), crate::call::pointers(rasts.iter().map(|v| v.inner())), crate::call::copies(spans.iter().map(|v| v.inner())), spans.len(), Into::<i32>::into(band));

    /// Return the width in pixels of a raster.
    #[doc(alias = "raster_width")]
    fn width(&self) -> i32 = raster_width(self.inner());
    }

    /// Return the addition of a raster and a float, pixel by pixel.
    ///
    /// Over each operand type `ops::Add` is implemented for.
    #[doc(alias = "add_raster_float")]
    #[doc(alias = "add_raster_raster")]
    pub fn add<O: ops::Add<Raster>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::add_of(self.inner(), other) }
    }

    /// Return the division of a raster and a float, pixel by pixel.
    ///
    /// Over each operand type `ops::Div` is implemented for.
    #[doc(alias = "div_raster_float")]
    #[doc(alias = "div_raster_raster")]
    pub fn div<O: ops::Div<Raster>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::div_of(self.inner(), other) }
    }

    /// Return the multiplication of a raster and a float, pixel by pixel.
    ///
    /// Over each operand type `ops::Mul` is implemented for.
    #[doc(alias = "mul_raster_float")]
    #[doc(alias = "mul_raster_raster")]
    pub fn mul<O: ops::Mul<Raster>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::mul_of(self.inner(), other) }
    }

    /// Return the subtraction of a raster and a float, pixel by pixel.
    ///
    /// Over each operand type `ops::Sub` is implemented for.
    #[doc(alias = "sub_raster_float")]
    #[doc(alias = "sub_raster_raster")]
    pub fn sub<O: ops::Sub<Raster>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::sub_of(self.inner(), other) }
    }
}

impl crate::call::FromPtr for Raster {
    type C = meos_sys::Raster;
    fn from_ptr(ptr: *mut meos_sys::Raster) -> Self {
        Self::from_inner(ptr)
    }
}

impl Clone for Raster {
    fn clone(&self) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::raster_copy(self.inner())) })
    }
}

impl Hash for Raster {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u32(unsafe { meos_call!(meos_sys::raster_hash(self.inner())) });
    }
}
