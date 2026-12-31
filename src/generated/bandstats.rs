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

use crate::ParseError;
use std::{ffi::c_void, ptr};

/// A BandStats of MEOS: the `BandStats` it owns, released when dropped.
pub struct BandStats {
    inner: ptr::NonNull<meos_sys::BandStats>,
}

// SAFETY: one block MEOS allocated, with no reference to the thread that made it.
unsafe impl Send for BandStats {}

impl Drop for BandStats {
    fn drop(&mut self) {
        unsafe { meos_sys::meos_free(self.inner.as_ptr().cast::<c_void>()) }
    }
}

impl BandStats {
    /// The `BandStats` the value owns.
    pub fn inner(&self) -> *const meos_sys::BandStats {
        self.inner.as_ptr()
    }

    /// The value owning `inner`, a `BandStats` MEOS allocated.
    ///
    /// # Panics
    /// On a null pointer.
    pub fn from_inner(inner: *mut meos_sys::BandStats) -> Self {
        Self {
            inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }

    /// The value owning `inner`, or `None` where MEOS answers no BandStats.
    pub fn from_nullable(inner: *mut meos_sys::BandStats) -> Option<Self> {
        ptr::NonNull::new(inner).map(|inner| Self { inner })
    }

    methods! {

    /// Return the number of pixels of raster band statistics.
    #[doc(alias = "bandstats_count")]
    fn count(&self) -> i64 = bandstats_count(self.inner());

    /// Return raster band statistics from the text of their summarystats record.
    #[doc(alias = "bandstats_in")]
    fn in_(str: &str) -> Result<BandStats, ParseError> = bandstats_in(str) [read str];

    /// Return in the last argument the maximum of raster band statistics.
    #[doc(alias = "bandstats_max")]
    fn max(&self) -> Option<f64> = bandstats_max(self.inner(), &raw mut result) [found result];

    /// Return in the last argument the mean of raster band statistics.
    #[doc(alias = "bandstats_mean")]
    fn mean(&self) -> Option<f64> = bandstats_mean(self.inner(), &raw mut result) [found result];

    /// Return in the last argument the minimum of raster band statistics.
    #[doc(alias = "bandstats_min")]
    fn min(&self) -> Option<f64> = bandstats_min(self.inner(), &raw mut result) [found result];

    /// Return the text of the summarystats record of raster band statistics.
    #[doc(alias = "bandstats_out")]
    fn out(&self) -> String = bandstats_out(self.inner(), &raw mut size_out) [sized size_out];

    /// Return in the last argument the standard deviation of band statistics.
    #[doc(alias = "bandstats_stddev")]
    fn stddev(&self) -> Option<f64> = bandstats_stddev(self.inner(), &raw mut result) [found result];

    /// Return in the last argument the sum of raster band statistics.
    #[doc(alias = "bandstats_sum")]
    fn sum(&self) -> Option<f64> = bandstats_sum(self.inner(), &raw mut result) [found result];
    }
}

impl crate::call::FromPtr for BandStats {
    type C = meos_sys::BandStats;
    fn from_ptr(ptr: *mut meos_sys::BandStats) -> Self {
        Self::from_inner(ptr)
    }
}

impl Clone for BandStats {
    fn clone(&self) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::bandstats_copy(self.inner())) })
    }
}
