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

//! The arrays MEOS fills beside the array it answers, as GoMEOS's
//! types/example_filled_arrays_test.go and JMEOS's FilledArrayTest read them.
#![cfg(feature = "geos")]

use chrono::{TimeZone, Utc};
use meos::*;

#[test]
fn the_instants_of_a_point_are_parallel_arrays() {
    let point: TGeomPoint =
        "[POINT Z(1 2 3)@2000-01-01 00:00:00+00, POINT Z(4 5 6)@2000-01-02 00:00:00+00]".parse().unwrap();
    let coords = point.coords();
    assert_eq!(coords.xcoords, [1.0, 4.0]);
    assert_eq!(coords.ycoords, [2.0, 5.0]);
    assert_eq!(coords.zcoords, [3.0, 6.0]);
    assert_eq!(coords.times, [1, 2].map(|day| Utc.with_ymd_and_hms(2000, 1, day, 0, 0, 0).unwrap()));
}

#[test]
fn a_point_without_z_answers_no_z_coordinate() {
    let point: TGeomPoint = "[POINT(1 2)@2000-01-01, POINT(4 5)@2000-01-02]".parse().unwrap();
    let coords = point.coords();
    assert_eq!(coords.ycoords, [2.0, 5.0]);
    assert!(coords.zcoords.is_empty());
    assert_eq!(coords.times.len(), 2);
}

#[test]
fn the_cells_of_a_histogram_hold_the_rows() {
    let points: Vec<TGeomPoint> =
        (0..100).map(|k| format!("POINT({k} {k})@2000-01-01").parse().unwrap()).collect();
    let cells = NDStats::make(&points, 100).histogram();
    assert_eq!(cells.boxes.len(), cells.values.len());
    assert!((cells.values.iter().sum::<f64>() - 100.0).abs() < 1e-6);
}

#[test]
fn a_nodata_pixel_is_none() {
    let empty = Raster::make_empty(2, 1, 0.0, 0.0, 1.0, -1.0, 0.0, 0.0, 0).unwrap();
    let band = empty.add_band(1, "64BF", 0.0, 0.0, true).unwrap();
    assert_eq!(band.dump_values(1, true), [None, None]);
    assert_eq!(band.dump_values(1, false), [Some(0.0), Some(0.0)]);
    let full = empty.add_band(1, "64BF", 7.0, 0.0, true).unwrap();
    assert_eq!(full.dump_values(1, true), [Some(7.0), Some(7.0)]);
}

/// An absent key is skipped, as SQL skips a NULL of the array of keys.
#[test]
fn an_absent_element_of_an_array_is_null() {
    let set = JsonbSet::from_text(r#"{"{\"a\": 1, \"b\": 2}"}"#).unwrap();
    assert_eq!(set.delete_array(&[Some("a"), None]), set.delete_array(&[Some("a")]));
    assert_ne!(set.delete_array(&[None]), set.delete_array(&[Some("a")]));
}
