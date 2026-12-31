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

//! The records of arrays the members answer, named by the MEOS-API catalog.

use super::{Geometry, STBox};
use chrono::{DateTime, Utc};

/// A row `temporal_dyn_time_warp_path` answers, with the columns of its SQL function.
#[derive(Clone, Debug, PartialEq)]
pub struct DynTimeWarpPath {
    /// The i.
    pub i: i32,
    /// The j.
    pub j: i32,
}

/// A row `temporal_frechet_distance_path` answers, with the columns of its SQL function.
#[derive(Clone, Debug, PartialEq)]
pub struct FrechetDistancePath {
    /// The i.
    pub i: i32,
    /// The j.
    pub j: i32,
}

/// A row `raster_dump_as_polygons` answers, with the columns of its SQL function.
#[derive(Clone, Debug, PartialEq)]
pub struct GeomVal {
    /// The geom.
    pub geom: Geometry,
    /// The val.
    pub val: f64,
}

/// The cells of the histogram of spatial statistics as parallel arrays: the box of each cell and its value.
#[derive(Clone, Debug, PartialEq)]
pub struct HistogramCells {
    /// The boxes.
    pub boxes: Vec<STBox>,
    /// The values.
    pub values: Vec<f64>,
}

/// A row `raster_pixel_as_points` answers, with the columns of its SQL function.
#[derive(Clone, Debug, PartialEq)]
pub struct PixelAsPoints {
    /// The geom.
    pub geom: Geometry,
    /// The val.
    pub val: f64,
    /// The x.
    pub x: i32,
    /// The y.
    pub y: i32,
}

/// The instants of a temporal point as parallel arrays: the x, y and z coordinates and the timestamps, no z coordinates for a point without Z.
#[derive(Clone, Debug, PartialEq)]
pub struct PointCoords {
    /// The xcoords.
    pub xcoords: Vec<f64>,
    /// The ycoords.
    pub ycoords: Vec<f64>,
    /// The zcoords.
    pub zcoords: Vec<f64>,
    /// The times.
    pub times: Vec<DateTime<Utc>>,
}

/// A row `raster_value_count` answers, with the columns of its SQL function.
#[derive(Clone, Debug, PartialEq)]
pub struct ValueCount {
    /// The value.
    pub value: f64,
    /// The count.
    pub count: u32,
}
