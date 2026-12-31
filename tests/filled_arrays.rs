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

/// A raster of 3 columns and 2 rows, made as `#a_nodata_pixel_is_none` makes its own, whose
/// pixels are 1 1 2 above 1 - 2, `-` having no data.
fn raster() -> Raster {
    let empty = Raster::make_empty(3, 2, 0.0, 2.0, 1.0, -1.0, 0.0, 0.0, 0).unwrap();
    let band = empty.add_band(1, "64BF", 0.0, -9.0, true).unwrap();
    let rows: [&[Option<f64>]; 2] = [&[Some(1.0), Some(1.0), Some(2.0)], &[Some(1.0), None, Some(2.0)]];
    band.set_values(1, 1, 1, &rows, &[], false).unwrap()
}

#[test]
fn the_values_of_a_block_are_set_by_row() {
    let set = raster();
    let values = [Some(1.0), Some(1.0), Some(2.0), Some(1.0), None, Some(2.0)];
    assert_eq!(set.dump_values(1, true), values);
    // A pixel the second array marks keeps its value.
    let kept: [&[Option<bool>]; 2] = [&[Some(true), None, Some(false)], &[None, None, None]];
    let row: &[Option<f64>] = &[Some(7.0); 3];
    let sevens = set.set_values(1, 1, 1, &[row, row], &kept, false).unwrap();
    let values = [Some(1.0), Some(7.0), Some(7.0), Some(7.0), Some(7.0), Some(7.0)];
    assert_eq!(sevens.dump_values(1, true), values);
}

#[test]
#[should_panic(expected = "one length")]
fn the_rows_of_a_block_have_one_length() {
    let _ = raster().set_values(1, 1, 1, &[&[Some(1.0)], &[]], &[], false);
}

#[test]
fn the_values_of_a_band_are_counted() {
    let counts = raster().value_count(1, true, &[], 0.0);
    let mut counts: Vec<_> = counts.iter().map(|row| (row.value, row.count)).collect();
    counts.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(counts, [(1.0, 3), (2.0, 2)]);
    let twos = raster().value_count(1, true, &[2.0], 0.0);
    assert_eq!(twos.iter().map(|row| (row.value, row.count)).collect::<Vec<_>>(), [(2.0, 2)]);
}

#[test]
fn the_statistics_of_a_band_skip_a_pixel_without_data() {
    let stats = raster().summary_stats(1, true);
    assert_eq!(stats.count(), 5);
    assert_eq!((stats.sum(), stats.min(), stats.max()), (Some(7.0), Some(1.0), Some(2.0)));
}

#[test]
fn the_pixels_of_a_band_are_points() {
    let points = raster().pixel_as_points(1, true);
    let cells: Vec<_> = points.iter().map(|p| (p.x, p.y, p.val)).collect();
    assert_eq!(cells, [(1, 1, 1.0), (2, 1, 1.0), (3, 1, 2.0), (1, 2, 1.0), (3, 2, 2.0)]);
    assert_eq!(points[4].geom, "POINT(2 1)".parse().unwrap());
}

#[test]
fn the_polygons_of_a_band_cover_its_pixels() {
    let polygons = raster().dump_as_polygons(1, true);
    let mut areas: Vec<_> = polygons.iter().map(|p| (p.val, p.geom.area())).collect();
    areas.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(areas, [(1.0, Some(3.0)), (2.0, Some(2.0))]);
}

/// An absent key is skipped, as SQL skips a NULL of the array of keys.
#[test]
fn an_absent_element_of_an_array_is_null() {
    let set = JsonbSet::from_text(r#"{"{\"a\": 1, \"b\": 2}"}"#).unwrap();
    assert_eq!(set.delete_array(&[Some("a"), None]), set.delete_array(&[Some("a")]));
    assert_ne!(set.delete_array(&[None]), set.delete_array(&[Some("a")]));
}
