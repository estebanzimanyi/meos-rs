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

//! The members of `Raster` that read the values of a raster along a trajectory. They are
//! functions of the class, since their first argument is the trajectory, and take rasters,
//! raquets and spans as slices of references to them.

use chrono::{TimeZone, Utc};
use meos::{FloatSpan, RaQuet, Raster, TFloat, TGeomPoint, Temporal, TsTzSpan};

/// A raster of 3 columns and 1 row whose pixels hold `values`, its first pixel at the origin,
/// made as `#raster` of tests/filled_arrays.rs makes its own.
fn raster(values: [f64; 3]) -> Raster {
    let empty = Raster::make_empty(3, 1, 0.0, 1.0, 1.0, -1.0, 0.0, 0.0, 0).unwrap();
    let band = empty.add_band(1, "64BF", 0.0, -9.0, true).unwrap();
    band.set_values(1, 1, 1, &[&values.map(Some)], &[], false).unwrap()
}

/// A point that is at the center of each pixel at midnight of a day.
fn trajectory() -> TGeomPoint {
    "{Point(0.5 0.5)@2000-01-01 00:00:00+00, Point(1.5 0.5)@2000-01-02 00:00:00+00, \
     Point(2.5 0.5)@2000-01-03 00:00:00+00}"
        .parse()
        .unwrap()
}

fn span(text: &str) -> FloatSpan {
    text.parse().unwrap()
}

/// The values of a temporal float, in the order of its instants.
fn values(temp: &TFloat) -> Vec<f64> {
    let day = |d| Utc.with_ymd_and_hms(2000, 1, d, 0, 0, 0).unwrap();
    (1..=4).filter_map(|d| temp.value_at_timestamp(day(d))).collect()
}

#[test]
fn a_raster_is_read_along_a_trajectory() {
    let (traj, rast) = (trajectory(), raster([1.0, 5.0, 3.0]));
    let read = Raster::value(&traj, &rast, 1, true, "nearest").unwrap();
    assert_eq!(values(&read), [1.0, 5.0, 3.0]);
}

#[test]
fn the_band_and_the_span_keep_their_own_places() {
    // SQL takes the span before the band and C after it.
    let (traj, rast) = (trajectory(), raster([1.0, 5.0, 3.0]));
    assert_eq!(Raster::e_value(&traj, &rast, 1, &span("[4, 6]")), Some(true));
    assert_eq!(Raster::e_value(&traj, &rast, 1, &span("[7, 9]")), Some(false));
    assert_eq!(Raster::a_value(&traj, &rast, 1, &span("[1, 5]")), Some(true));
    assert_eq!(Raster::a_value(&traj, &rast, 1, &span("[2, 5]")), Some(false));
    assert_eq!(Raster::at_value(&traj, &rast, 1, &span("[4, 6]")).unwrap().num_instants(), 1);
    assert_eq!(Raster::minus_value(&traj, &rast, 1, &span("[4, 6]")).unwrap().num_instants(), 2);
}

#[test]
fn a_series_reads_each_raster_in_its_period() {
    let (first, second) = (raster([1.0, 5.0, 3.0]), raster([10.0, 50.0, 30.0]));
    let early: TsTzSpan = "[2000-01-01 00:00:00+00, 2000-01-02 00:00:00+00)".parse().unwrap();
    let late: TsTzSpan = "[2000-01-02 00:00:00+00, 2000-01-04 00:00:00+00)".parse().unwrap();
    let read = Raster::value_series(&trajectory(), &[&first, &second], &[&early, &late], 1).unwrap();
    assert_eq!(values(&read), [1.0, 50.0, 30.0]);
}

#[test]
fn the_tiles_of_an_array_are_read_along_a_trajectory() {
    // The cell of zoom 0 is the whole Web Mercator square: two rows of two pixels.
    let world = RaQuet::make(0x480f_ffff_ffff_ffff_u64, 2, 2, "8BUI", 0.0, false, &[1, 2, 3, 4]).unwrap();
    let traj: TGeomPoint = "SRID=4326;{Point(-90 45)@2000-01-01 00:00:00+00, \
         Point(90 45)@2000-01-02 00:00:00+00, Point(90 -45)@2000-01-03 00:00:00+00}"
        .parse()
        .unwrap();
    let read = Raster::tile_value(&traj, &world).unwrap();
    assert_eq!(values(&read), [1.0, 2.0, 4.0]);
    let read = Raster::tile_value_array(&traj, &[&world]).unwrap();
    assert_eq!(values(&read), [1.0, 2.0, 4.0]);
    assert_eq!(Raster::e_tile_value(&traj, &world, &span("[3, 3]")), Some(false));
}
