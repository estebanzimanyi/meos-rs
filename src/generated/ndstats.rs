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

use super::HistogramCells;
use std::ptr;

/// A NDStats of MEOS: the `NDStats` it owns, released when dropped.
pub struct NDStats {
    inner: ptr::NonNull<meos_sys::NDStats>,
}

// SAFETY: one block MEOS allocated, with no reference to the thread that made it.
unsafe impl Send for NDStats {}

impl Drop for NDStats {
    fn drop(&mut self) {
        unsafe { meos_sys::tspatial_stats_free(self.inner.as_ptr()) }
    }
}

impl NDStats {
    /// The `NDStats` the value owns.
    pub fn inner(&self) -> *const meos_sys::NDStats {
        self.inner.as_ptr()
    }

    /// The value owning `inner`, a `NDStats` MEOS allocated.
    ///
    /// # Panics
    /// On a null pointer.
    pub fn from_inner(inner: *mut meos_sys::NDStats) -> Self {
        Self {
            inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }

    /// The value owning `inner`, or `None` where MEOS answers no NDStats.
    pub fn from_nullable(inner: *mut meos_sys::NDStats) -> Option<Self> {
        ptr::NonNull::new(inner).map(|inner| Self { inner })
    }

    methods! {

    /// Return the statistics of spatiotemporal values written by #tspatial_stats_serialize.
    #[doc(alias = "tspatial_stats_deserialize")]
    fn deserialize(bytes: &[u8]) -> NDStats = tspatial_stats_deserialize(bytes, bytes.len());

    /// Return the statistics of geometries or geographies written by #geo_stats_serialize.
    #[doc(alias = "geo_stats_deserialize")]
    fn deserialize_geo(bytes: &[u8]) -> NDStats = geo_stats_deserialize(bytes, bytes.len());

    /// Return the cells of the histogram of the statistics of spatial or spatiotemporal values as an array of boxes.
    #[doc(alias = "tspatial_stats_histogram")]
    fn histogram(&self) -> HistogramCells = tspatial_stats_histogram(self.inner(), &raw mut values, &raw mut count) [blocks count answered values => HistogramCells { boxes: answered, values }];

    /// Return the statistics of an array of spatiotemporal values.
    #[doc(alias = "tspatial_stats_make")]
    fn make(temparr: &[impl crate::Temporal], nbins: impl Into<i32>) -> NDStats = tspatial_stats_make(crate::call::temporals(temparr), temparr.len(), Into::<i32>::into(nbins));

    /// Return the bytes of the statistics of spatiotemporal values, read back by #tspatial_stats_deserialize.
    #[doc(alias = "tspatial_stats_serialize")]
    fn serialize(&self) -> Vec<u8> = tspatial_stats_serialize(self.inner(), &raw mut size_out) [sized size_out];

    /// Return the bytes of the statistics of geometries or geographies, read back by #geo_stats_deserialize.
    #[doc(alias = "geo_stats_serialize")]
    fn serialize_geo(&self) -> Vec<u8> = geo_stats_serialize(self.inner(), &raw mut size_out) [sized size_out];
    }
}

impl crate::call::FromPtr for NDStats {
    type C = meos_sys::NDStats;
    fn from_ptr(ptr: *mut meos_sys::NDStats) -> Self {
        Self::from_inner(ptr)
    }
}
