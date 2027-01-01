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

use super::{ops, STBox};
use crate::ParseError;
use std::{ffi::c_void, ptr};

/// A Geometry of MEOS: the `GSERIALIZED` it owns, released when dropped.
pub struct Geometry {
    inner: ptr::NonNull<meos_sys::GSERIALIZED>,
}

// SAFETY: one block MEOS allocated, with no reference to the thread that made it.
unsafe impl Send for Geometry {}

impl Drop for Geometry {
    fn drop(&mut self) {
        unsafe { meos_sys::meos_free(self.inner.as_ptr().cast::<c_void>()) }
    }
}

impl Geometry {
    /// The `GSERIALIZED` the value owns.
    pub fn inner(&self) -> *const meos_sys::GSERIALIZED {
        self.inner.as_ptr()
    }

    /// The value owning `inner`, a `GSERIALIZED` MEOS allocated.
    ///
    /// # Panics
    /// On a null pointer.
    pub fn from_inner(inner: *mut meos_sys::GSERIALIZED) -> Self {
        Self {
            inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }

    /// The value owning `inner`, or `None` where MEOS answers no GSERIALIZED.
    pub fn from_nullable(inner: *mut meos_sys::GSERIALIZED) -> Option<Self> {
        ptr::NonNull::new(inner).map(|inner| Self { inner })
    }

    methods! {

    /// Return the affine transformation of a geometry, which translates, rotates and scales it in one step.
    #[doc(alias = "geo_affine")]
    #[allow(clippy::too_many_arguments)]
    fn affine(&self, a: impl Into<f64>, b: impl Into<f64>, c: impl Into<f64>, d: impl Into<f64>, e: impl Into<f64>, f: impl Into<f64>, g: impl Into<f64>, h: impl Into<f64>, i: impl Into<f64>, xoff: impl Into<f64>, yoff: impl Into<f64>, zoff: impl Into<f64>) -> Geometry = geo_affine(self.inner(), Into::<f64>::into(a), Into::<f64>::into(b), Into::<f64>::into(c), Into::<f64>::into(d), Into::<f64>::into(e), Into::<f64>::into(f), Into::<f64>::into(g), Into::<f64>::into(h), Into::<f64>::into(i), Into::<f64>::into(xoff), Into::<f64>::into(yoff), Into::<f64>::into(zoff));

    /// Return the area of a geometry or a geography, the one of a geography in square meters.
    #[doc(alias = "geo_area")]
    fn area(&self) -> Option<f64> = geo_area(self.inner(), true) [no_answer];

    /// Return the union of an array of geometries.
    #[doc(alias = "geom_array_union")]
    fn array_union(gsarr: &[&Geometry]) -> Option<Geometry> = geom_array_union(crate::call::pointers(gsarr.iter().map(|v| v.inner())), gsarr.len());

    /// Return the Well-Known Binary (WKB) representation of a geometry/geography.
    #[doc(alias = "geo_as_wkb")]
    fn as_binary(&self, variant: impl Into<u8>) -> Vec<u8> = geo_as_wkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return the Extended Well-Known Binary (EWKB) representation of a geometry/geography.
    #[doc(alias = "geo_as_ewkb")]
    fn as_ewkb(&self, variant: impl Into<u8>) -> Vec<u8> = geo_as_ewkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return the Extended Well-Known Text (EWKT) representation of a geometry/geography.
    #[doc(alias = "geo_as_ewkt")]
    fn as_ewkt(&self, maxdd: impl Into<i32>) -> String = geo_as_ewkt(self.inner(), Into::<i32>::into(maxdd), &raw mut size_out) [sized size_out];

    /// Return the GeoJSON representation of a geometry/geography.
    #[doc(alias = "geo_as_geojson")]
    fn as_geo_json(&self, option: impl Into<i32>, maxdd: impl Into<i32>, srs: Option<&str>) -> String = geo_as_geojson(self.inner(), Into::<i32>::into(option), Into::<i32>::into(maxdd), srs, &raw mut size_out) [sized size_out];

    /// Return the ASCII hex-encoded Extended Well-Known Binary (HexEWKB) representation of a geometry/geography.
    #[doc(alias = "geo_as_hexewkb")]
    fn as_hexewkb(&self, variant: impl Into<u8>) -> String = geo_as_hexewkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return the ASCII hex-encoded Well-Known Binary (HexWKB) representation of a geometry/geography.
    #[doc(alias = "geo_as_hexwkb")]
    fn as_hexwkb(&self, variant: impl Into<u8>) -> String = geo_as_hexwkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return the Scalable Vector Graphics (SVG) path data of a geometry/geography.
    #[doc(alias = "geo_as_svg")]
    fn as_svg(&self, relative: impl Into<bool>, maxdd: impl Into<i32>) -> String = geo_as_svg(self.inner(), Into::<bool>::into(relative), Into::<i32>::into(maxdd), &raw mut size_out) [sized size_out];

    /// Return the Well-Known Text (WKT) representation of a geometry/geography.
    #[doc(alias = "geo_as_text")]
    fn as_text(&self, maxdd: impl Into<i32>) -> String = geo_as_text(self.inner(), Into::<i32>::into(maxdd), &raw mut size_out) [sized size_out];

    /// Return in the last argument the azimuth of a segment defined by two points.
    #[doc(alias = "geom_azimuth")]
    fn azimuth(&self, gs2: &Geometry) -> Option<f64> = geom_azimuth(self.inner(), gs2.inner(), &raw mut result) [found result];

    /// Return the boundary of a geometry.
    #[doc(alias = "geom_boundary")]
    fn boundary(&self) -> Option<Geometry> = geom_boundary(self.inner());

    /// Return the buffer of a geometry/geography at a given distance.
    #[doc(alias = "geom_buffer")]
    fn buffer(&self, size: impl Into<f64>, options: &str) -> Option<Geometry> = geom_buffer(self.inner(), Into::<f64>::into(size), options);

    /// Return the centroid of a geometry or a geography.
    #[doc(alias = "geo_centroid")]
    fn centroid(&self) -> Option<Geometry> = geo_centroid(self.inner(), true);

    /// Return an array of integers specifying the cluster number assigned to the input geometries using the DBSCAN algorithm.
    #[doc(alias = "geo_cluster_dbscan")]
    fn cluster_dbscan(geoms: &[&Geometry], tolerance: impl Into<f64>, minpoints: impl Into<i32>) -> Vec<u32> = geo_cluster_dbscan(crate::call::pointers(geoms.iter().map(|v| v.inner())), geoms.len(), Into::<f64>::into(tolerance), Into::<i32>::into(minpoints), &raw mut count) [array count];

    /// Return an array of integers specifying the cluster number assigned to the input geometries using the k-means algorithm.
    #[doc(alias = "geo_cluster_kmeans")]
    fn cluster_k_means(geoms: &[&Geometry], k: impl Into<u32>) -> Vec<i32> = geo_cluster_kmeans(crate::call::pointers(geoms.iter().map(|v| v.inner())), geoms.len(), Into::<u32>::into(k), &raw mut count) [array count];

    /// Collect the array of geometries/geographies into a geo collection.
    #[doc(alias = "geo_collect_garray")]
    fn collect_garray(gsarr: &[&Geometry]) -> Option<Geometry> = geo_collect_garray(crate::call::pointers(gsarr.iter().map(|v| v.inner())), gsarr.len());

    /// Return true if the first geometry or geography contains the second one.
    #[doc(alias = "geo_contains")]
    fn contains(&self, gs2: &Geometry) -> bool = geo_contains(self.inner(), gs2.inner());

    /// Return the convex hull of a geometry.
    #[doc(alias = "geom_convex_hull")]
    fn convex_hull(&self) -> Option<Geometry> = geom_convex_hull(self.inner());

    /// Return true if the first geometry or geography covers the second one.
    #[doc(alias = "geo_covers")]
    fn covers(&self, gs2: &Geometry) -> bool = geo_covers(self.inner(), gs2.inner());

    /// Return the difference of two geometries.
    #[doc(alias = "geom_difference2d")]
    fn difference2d(&self, gs2: &Geometry) -> Option<Geometry> = geom_difference2d(self.inner(), gs2.inner());

    /// Return true if two geometries or two geographies are disjoint.
    #[doc(alias = "geo_disjoint")]
    fn disjoint(&self, gs2: &Geometry, spheroid: impl Into<bool>) -> bool = geo_disjoint(self.inner(), gs2.inner(), Into::<bool>::into(spheroid));

    /// Return the distance of two geometries or two geographies.
    #[doc(alias = "geo_distance")]
    fn distance(&self, gs2: &Geometry) -> Option<f64> = geo_distance(self.inner(), gs2.inner(), true) [no_answer];

    /// Return true if two geometries or two geographies are within a distance.
    #[doc(alias = "geo_dwithin")]
    fn dwithin(&self, gs2: &Geometry, dist: impl Into<f64>) -> bool = geo_dwithin(self.inner(), gs2.inner(), Into::<f64>::into(dist), true);

    /// Return true if the geometries/geographies are equal, false otherwise.
    #[doc(alias = "geo_equals")]
    fn equals(&self, gs2: &Geometry) -> bool = geo_equals(self.inner(), gs2.inner());

    /// Return a geometry/geography from its EWKB representation.
    #[doc(alias = "geo_from_ewkb")]
    fn from_ewkb(wkb: &[u8], srid: impl Into<i32>) -> Result<Geometry, ParseError> = geo_from_ewkb(wkb, wkb.len(), Into::<i32>::into(srid)) [read];

    /// Return a geometry from its Well-Known Text (WKT) or Extended Well-Known Text (EWKT) representation.
    #[doc(alias = "geom_from_ewkt")]
    fn from_ewkt(ewkt: &str) -> Result<Geometry, ParseError> = geom_from_ewkt(ewkt) [read ewkt];

    /// Return a geometry from its GeoJSON representation.
    #[doc(alias = "geo_from_geojson")]
    fn from_geo_json(geojson: &str) -> Result<Geometry, ParseError> = geo_from_geojson(geojson) [read geojson];

    /// Return a geometry from its ASCII hex-encoded Well-Known Binary (HexWKB) or Extended Well-Known Binary (HexEWKB) representation.
    #[doc(alias = "geom_from_hexewkb")]
    fn from_hexewkb(hexwkb: &str) -> Result<Geometry, ParseError> = geom_from_hexewkb(hexwkb) [read hexwkb];

    /// Return a geometry/geography from its WKT representation (and optionally a SRID).
    #[doc(alias = "geo_from_text")]
    fn from_text(wkt: &str, srid: impl Into<i32>) -> Result<Geometry, ParseError> = geo_from_text(wkt, Into::<i32>::into(srid)) [read wkt];

    /// Return a copy of the n-th composing geometry of a geometry.
    #[doc(alias = "geo_geometry_n")]
    fn geometry_n(&self, n: impl Into<i32>) -> Option<Geometry> = geo_geometry_n(self.inner(), Into::<i32>::into(n));

    /// Return a geometry from its Well-Known Text (WKT), Well-Known Binary (WKB) or GeoJSON representation.
    #[doc(alias = "geom_in")]
    fn in_(str: &str, typmod: impl Into<i32>) -> Result<Geometry, ParseError> = geom_in(str, Into::<i32>::into(typmod)) [read str];

    /// Return an overlay of two geometries of which one at least carries a Z or an M ordinate.
    #[doc(alias = "geom_intersection2d")]
    fn intersection2d(&self, gs2: &Geometry) -> Option<Geometry> = geom_intersection2d(self.inner(), gs2.inner());

    /// Return true if two geometries or two geographies intersect.
    #[doc(alias = "geo_intersects")]
    fn intersects(&self, gs2: &Geometry, spheroid: impl Into<bool>) -> bool = geo_intersects(self.inner(), gs2.inner(), Into::<bool>::into(spheroid));

    /// Return true if a geometry/geography is empty.
    #[doc(alias = "geo_is_empty")]
    fn is_empty(&self) -> bool = geo_is_empty(self.inner());

    /// Return true if a geometry has no anomalous point, which is a point at which it crosses or touches itself.
    #[doc(alias = "geom_is_simple")]
    fn is_simple(&self) -> bool = geom_is_simple(self.inner());

    /// Return true if a geometry is unitary, that is, not a collection.
    #[doc(alias = "geo_is_unitary")]
    fn is_unitary(&self) -> bool = geo_is_unitary(self.inner());

    /// Return the length of a geometry or a geography, the one of a geography in meters.
    #[doc(alias = "geo_length")]
    fn length(&self) -> Option<f64> = geo_length(self.inner(), true) [no_answer];

    /// Return a line from an array of geometries/geographies.
    #[doc(alias = "geo_makeline_garray")]
    fn makeline_garray(gsarr: &[&Geometry]) -> Option<Geometry> = geo_makeline_garray(crate::call::pointers(gsarr.iter().map(|v| v.inner())), gsarr.len());

    /// Return the maximum distance of two geometries.
    #[doc(alias = "geo_max_distance")]
    fn max_distance(&self, gs2: &Geometry) -> Option<f64> = geo_max_distance(self.inner(), gs2.inner()) [no_answer];

    /// Return the size in bytes of a geometry.
    #[doc(alias = "geo_mem_size")]
    fn mem_size(&self) -> i32 = geo_mem_size(self.inner());

    /// Return an array of spatiotemporal boxes obtained by merging the boxes of the consecutive segments of a (multi)line, each time the consecutive pair whose union adds the least size to theirs, until a box holds on average a number of them.
    #[doc(alias = "geo_merge_each_n_stboxes")]
    fn merge_each_n_stboxes(&self, elem_count: impl Into<i32>) -> Vec<STBox> = geo_merge_each_n_stboxes(self.inner(), Into::<i32>::into(elem_count), &raw mut count) [block count];

    /// Return an array of N spatiotemporal boxes obtained by merging the boxes of the consecutive segments of a (multi)line, each time the consecutive pair whose union adds the least size to theirs.
    #[doc(alias = "geo_merge_n_stboxes")]
    fn merge_n_stboxes(&self, box_count: impl Into<i32>) -> Vec<STBox> = geo_merge_n_stboxes(self.inner(), Into::<i32>::into(box_count), &raw mut count) [block count];

    /// Return an array of spatiotemporal boxes obtained by merging the boxes of the consecutive segments of a (multi)line into those a query of the extents of a query box is expected to read least.
    #[doc(alias = "geo_merge_query_stboxes")]
    fn merge_query_stboxes(&self, query: &STBox) -> Vec<STBox> = geo_merge_query_stboxes(self.inner(), query.inner(), &raw mut count) [block count];

    /// Return the number of composing geometries of a geometry.
    #[doc(alias = "geo_num_geometries")]
    fn num_geometries(&self) -> i32 = geo_num_geometries(self.inner());

    /// Return the number of points of a geometry.
    #[doc(alias = "geo_num_points")]
    fn num_points(&self) -> i32 = geo_num_points(self.inner());

    /// Return the oriented envelope (a.k.a. minimum-area rotated rectangle) of a geometry.
    #[doc(alias = "geom_oriented_envelope")]
    fn oriented_envelope(&self) -> Option<Geometry> = geom_oriented_envelope(self.inner());

    /// Return the ASCII hex-encoded Well-Known Binary (HexWKB) representation of a geometry/geography.
    #[doc(alias = "geo_out")]
    fn out(&self) -> String = geo_out(self.inner(), &raw mut size_out) [sized size_out];

    /// Return the perimeter of a geometry or a geography, the one of a geography in meters.
    #[doc(alias = "geo_perimeter")]
    fn perimeter(&self) -> Option<f64> = geo_perimeter(self.inner(), true) [no_answer];

    /// Return a MultiPoint containing all the coordinates of a geometry.
    #[doc(alias = "geo_points")]
    fn points(&self) -> Option<Geometry> = geo_points(self.inner());

    /// Return the DE-9IM intersection matrix of two geometries.
    #[doc(alias = "geo_relate")]
    fn relate(&self, gs2: &Geometry) -> String = geo_relate(self.inner(), gs2.inner(), &raw mut size_out) [sized size_out];

    /// Return true if the DE-9IM intersection matrix of two geometries matches a pattern.
    #[doc(alias = "geo_relate_pattern")]
    fn relate_pattern(&self, gs2: &Geometry, patt: &str) -> bool = geo_relate_pattern(self.inner(), gs2.inner(), patt);

    /// Reverse vertex order of a geometry.
    #[doc(alias = "geo_reverse")]
    fn reverse(&self) -> Option<Geometry> = geo_reverse(self.inner());

    /// Return a geometry rotated counter-clockwise around a point.
    #[doc(alias = "geo_rotate")]
    fn rotate(&self, angle: impl Into<f64>, x0: impl Into<f64>, y0: impl Into<f64>) -> Geometry = geo_rotate(self.inner(), Into::<f64>::into(angle), Into::<f64>::into(x0), Into::<f64>::into(y0));

    /// Return a geometry rotated counter-clockwise around a point geometry.
    #[doc(alias = "geo_rotate_origin")]
    fn rotate_origin(&self, angle: impl Into<f64>, origin: &Geometry) -> Geometry = geo_rotate_origin(self.inner(), Into::<f64>::into(angle), origin.inner());

    /// Return a geometry rotated counter-clockwise around the x axis.
    #[doc(alias = "geo_rotate_x")]
    fn rotate_x(&self, angle: impl Into<f64>) -> Geometry = geo_rotate_x(self.inner(), Into::<f64>::into(angle));

    /// Return a geometry rotated counter-clockwise around the y axis.
    #[doc(alias = "geo_rotate_y")]
    fn rotate_y(&self, angle: impl Into<f64>) -> Geometry = geo_rotate_y(self.inner(), Into::<f64>::into(angle));

    /// Return a geometry rotated counter-clockwise around the z axis.
    #[doc(alias = "geo_rotate_z")]
    fn rotate_z(&self, angle: impl Into<f64>) -> Geometry = geo_rotate_z(self.inner(), Into::<f64>::into(angle));

    /// Return a geometry with the precision of the coordinates set to a number of decimal places.
    #[doc(alias = "geo_round")]
    fn round(&self, maxdd: impl Into<i32>) -> Geometry = geo_round(self.inner(), Into::<i32>::into(maxdd));

    /// Return true if the geometries/geographies are equal vertex by vertex.
    #[doc(alias = "geo_same")]
    fn same(&self, gs2: &Geometry) -> bool = geo_same(self.inner(), gs2.inner());

    /// Scale a geometry by the given factors along the x, y, and z axes.
    #[doc(alias = "geo_scale")]
    fn scale(&self, xfactor: impl Into<f64>, yfactor: impl Into<f64>, zfactor: impl Into<f64>) -> Geometry = geo_scale(self.inner(), Into::<f64>::into(xfactor), Into::<f64>::into(yfactor), Into::<f64>::into(zfactor));

    /// Return a geometry scaled by the factors a point states.
    #[doc(alias = "geo_scale_geo")]
    fn scale_geo(&self, scale: &Geometry) -> Option<Geometry> = geo_scale_geo(self.inner(), scale.inner());

    /// Return a geometry scaled by the factors a point states, about a point geometry.
    #[doc(alias = "geo_scale_geo_origin")]
    fn scale_geo_origin(&self, scale: &Geometry, sorigin: &Geometry) -> Option<Geometry> = geo_scale_geo_origin(self.inner(), scale.inner(), sorigin.inner());

    /// Return a geometry or a geography densified so that no segment is longer than a distance.
    #[doc(alias = "geo_segmentize")]
    fn segmentize(&self, max_seg_length: impl Into<f64>) -> Option<Geometry> = geo_segmentize(self.inner(), Into::<f64>::into(max_seg_length));

    /// Set the SRID of a geometry/geography.
    #[doc(alias = "geo_set_srid")]
    fn set_srid(&self, srid: impl Into<i32>) -> Geometry = geo_set_srid(self.inner(), Into::<i32>::into(srid));

    /// Return the shortest line of two geometries or two geographies.
    #[doc(alias = "geo_shortestline")]
    fn shortest_line(&self, gs2: &Geometry) -> Option<Geometry> = geo_shortestline(self.inner(), gs2.inner(), true);

    /// Return an array of spatial boxes from the segments of a (multi)linestring.
    #[doc(alias = "geo_split_each_n_stboxes")]
    fn split_each_n_stboxes(&self, elem_count: impl Into<i32>) -> Vec<STBox> = geo_split_each_n_stboxes(self.inner(), Into::<i32>::into(elem_count), &raw mut count) [block count];

    /// Return an array of N spatial boxes from the segments of a (multi)linestring.
    #[doc(alias = "geo_split_n_stboxes")]
    fn split_n_stboxes(&self, box_count: impl Into<i32>) -> Vec<STBox> = geo_split_n_stboxes(self.inner(), Into::<i32>::into(box_count), &raw mut count) [block count];

    /// Get the SRID of a geometry/geography.
    #[doc(alias = "geo_srid")]
    fn srid(&self) -> i32 = geo_srid(self.inner());

    /// Return an array of spatial boxes from the segments of a (mult)linestring.
    #[doc(alias = "geo_stboxes")]
    fn stboxes(&self) -> Vec<STBox> = geo_stboxes(self.inner(), &raw mut count) [block count];

    /// Return the symmetric difference of two geometries.
    #[doc(alias = "geom_symdifference2d")]
    fn symdifference2d(&self, gs2: &Geometry) -> Option<Geometry> = geom_symdifference2d(self.inner(), gs2.inner());

    /// Return a geography from a geometry.
    #[doc(alias = "geom_to_geog")]
    fn to_geog(&self) -> Geometry = geom_to_geog(self.inner());

    /// MEOS lifting for lat/lng conversions, plus the static adapter bodies that back them.
    #[doc(alias = "geo_to_h3index_cell")]
    fn to_h3index_cell(&self, resolution: impl Into<i32>) -> Option<u64> = geo_to_h3index_cell(self.inner(), Into::<i32>::into(resolution)) [no_answer];

    /// Geometry adapters between a QUADBIN cell and PostGIS geometries.
    #[doc(alias = "geo_to_quadbin_cell")]
    fn to_quadbin_cell(&self, resolution: impl Into<i32>) -> u64 = geo_to_quadbin_cell(self.inner(), Into::<i32>::into(resolution));

    /// Geometry adapters between an S2 cell and PostGIS geometries.
    #[doc(alias = "geo_to_s2cell_cell")]
    fn to_s2cell_cell(&self, resolution: impl Into<i32>) -> u64 = geo_to_s2cell_cell(self.inner(), Into::<i32>::into(resolution));

    /// Convert a geometry/geography into a spatiotemporal box.
    #[doc(alias = "geo_to_stbox")]
    fn to_stbox(&self) -> Option<STBox> = geo_to_stbox(self.inner());

    /// Return true if two geometries or two geographies touch.
    #[doc(alias = "geo_touches")]
    fn touches(&self, gs2: &Geometry) -> bool = geo_touches(self.inner(), gs2.inner());

    /// Return the geometry/geography transformed to an SRID.
    #[doc(alias = "geo_transform")]
    fn transform(&self, srid_to: impl Into<i32>) -> Geometry = geo_transform(self.inner(), Into::<i32>::into(srid_to));

    /// Return a geometry/geography transformed to another SRID using a pipeline.
    #[doc(alias = "geo_transform_pipeline")]
    fn transform_pipeline(&self, pipelinestr: &str, srid: impl Into<i32>, is_forward: impl Into<bool>) -> Geometry = geo_transform_pipeline(self.inner(), pipelinestr, Into::<i32>::into(srid), Into::<bool>::into(is_forward));

    /// Return a geometry translated by the given offsets.
    #[doc(alias = "geo_translate")]
    fn translate(&self, deltax: impl Into<f64>, deltay: impl Into<f64>, deltaz: impl Into<f64>) -> Geometry = geo_translate(self.inner(), Into::<f64>::into(deltax), Into::<f64>::into(deltay), Into::<f64>::into(deltaz));

    /// Return a geometry translated and then scaled.
    #[doc(alias = "geo_transscale")]
    fn transscale(&self, deltax: impl Into<f64>, deltay: impl Into<f64>, xfactor: impl Into<f64>, yfactor: impl Into<f64>) -> Geometry = geo_transscale(self.inner(), Into::<f64>::into(deltax), Into::<f64>::into(deltay), Into::<f64>::into(xfactor), Into::<f64>::into(yfactor));

    /// Return the unary union of a geometry.
    #[doc(alias = "geom_unary_union")]
    fn unary_union(&self) -> Option<Geometry> = geom_unary_union(self.inner());

    /// Return the union of two geometries.
    #[doc(alias = "geom_union2d")]
    fn union2d(&self, gs2: &Geometry) -> Option<Geometry> = geom_union2d(self.inner(), gs2.inner());
    }

    /// Return 1 if a geometry always contains a temporal geo, 0 if not, and -1 on error.
    ///
    /// Over each operand type `ops::AContains` is implemented for.
    #[doc(alias = "acontains_geo_tgeo")]
    pub fn a_contains<O: ops::AContains<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::a_contains_of(self.inner(), other) }
    }

    /// Return 1 if a geometry always covers a temporal geo, 0 if not, and -1 on error.
    ///
    /// Over each operand type `ops::ACovers` is implemented for.
    #[doc(alias = "acovers_geo_tgeo")]
    pub fn a_covers<O: ops::ACovers<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::a_covers_of(self.inner(), other) }
    }

    /// Return 1 if a geometry and a temporal geometry are always disjoint, 0 if not, and -1 on error.
    ///
    /// Over each operand type `ops::ADisjoint` is implemented for.
    #[doc(alias = "adisjoint_geo_tgeo")]
    pub fn a_disjoint<O: ops::ADisjoint<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::a_disjoint_of(self.inner(), other) }
    }

    /// Return 1 if a geometry and a temporal geo are always within a distance, 0 if not, -1 on error.
    ///
    /// Over each operand type `ops::ADwithin` is implemented for.
    #[doc(alias = "adwithin_geo_tgeo")]
    pub fn a_dwithin<O: ops::ADwithin<Geometry>>(
        &self,
        other: O,
        dist: f64,
        spheroid: bool,
    ) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::a_dwithin_of(self.inner(), other, dist, spheroid) }
    }

    /// Return true if a geo is always equal to a temporal geo.
    ///
    /// Over each operand type `ops::AEqual` is implemented for.
    #[doc(alias = "always_eq_geo_tgeo")]
    pub fn a_equal<O: ops::AEqual<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::a_equal_of(self.inner(), other) }
    }

    /// Return 1 if a geometry and a temporal geometry always intersect, 0 if not, and -1 on error.
    ///
    /// Over each operand type `ops::AIntersects` is implemented for.
    #[doc(alias = "aintersects_geo_tgeo")]
    pub fn a_intersects<O: ops::AIntersects<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::a_intersects_of(self.inner(), other) }
    }

    /// Return true if a geo is always different from a temporal geo.
    ///
    /// Over each operand type `ops::ANotEqual` is implemented for.
    #[doc(alias = "always_ne_geo_tgeo")]
    pub fn a_not_equal<O: ops::ANotEqual<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::a_not_equal_of(self.inner(), other) }
    }

    /// Return 1 if a geometry and a temporal geometry always touch, 0 if not, and -1 on error.
    ///
    /// Over each operand type `ops::ATouches` is implemented for.
    #[doc(alias = "atouches_geo_tgeo")]
    #[doc(alias = "atouches_geo_tpoint")]
    pub fn a_touches<O: ops::ATouches<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::a_touches_of(self.inner(), other) }
    }

    /// Return 1 if a geometry always contains a temporal geo, 0 if not, and -1 on error.
    ///
    /// Over each operand type `ops::AlwaysContains` is implemented for.
    #[doc(alias = "acontains_geo_tgeo")]
    pub fn always_contains<O: ops::AlwaysContains<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::always_contains_of(self.inner(), other) }
    }

    /// Return 1 if a geometry always covers a temporal geo, 0 if not, and -1 on error.
    ///
    /// Over each operand type `ops::AlwaysCovers` is implemented for.
    #[doc(alias = "acovers_geo_tgeo")]
    pub fn always_covers<O: ops::AlwaysCovers<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::always_covers_of(self.inner(), other) }
    }

    /// Return 1 if a geometry and a temporal geometry are always disjoint, 0 if not, and -1 on error.
    ///
    /// Over each operand type `ops::AlwaysDisjoint` is implemented for.
    #[doc(alias = "adisjoint_geo_tgeo")]
    pub fn always_disjoint<O: ops::AlwaysDisjoint<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::always_disjoint_of(self.inner(), other) }
    }

    /// Return 1 if a geometry and a temporal geo are always within a distance, 0 if not, -1 on error.
    ///
    /// Over each operand type `ops::AlwaysDwithin` is implemented for.
    #[doc(alias = "adwithin_geo_tgeo")]
    pub fn always_dwithin<O: ops::AlwaysDwithin<Geometry>>(
        &self,
        other: O,
        dist: f64,
        spheroid: bool,
    ) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::always_dwithin_of(self.inner(), other, dist, spheroid) }
    }

    /// Return true if a geo is always equal to a temporal geo.
    ///
    /// Over each operand type `ops::AlwaysEqual` is implemented for.
    #[doc(alias = "always_eq_geo_tgeo")]
    pub fn always_equal<O: ops::AlwaysEqual<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::always_equal_of(self.inner(), other) }
    }

    /// Return 1 if a geometry and a temporal geometry always intersect, 0 if not, and -1 on error.
    ///
    /// Over each operand type `ops::AlwaysIntersects` is implemented for.
    #[doc(alias = "aintersects_geo_tgeo")]
    pub fn always_intersects<O: ops::AlwaysIntersects<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::always_intersects_of(self.inner(), other) }
    }

    /// Return true if a geo is always different from a temporal geo.
    ///
    /// Over each operand type `ops::AlwaysNotEqual` is implemented for.
    #[doc(alias = "always_ne_geo_tgeo")]
    pub fn always_not_equal<O: ops::AlwaysNotEqual<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::always_not_equal_of(self.inner(), other) }
    }

    /// Return 1 if a geometry and a temporal geometry always touch, 0 if not, and -1 on error.
    ///
    /// Over each operand type `ops::AlwaysTouches` is implemented for.
    #[doc(alias = "atouches_geo_tgeo")]
    #[doc(alias = "atouches_geo_tpoint")]
    pub fn always_touches<O: ops::AlwaysTouches<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::always_touches_of(self.inner(), other) }
    }

    /// Return the temporal bearing between a point and a temporal point.
    ///
    /// Over each operand type `ops::Bearing` is implemented for.
    #[doc(alias = "bearing_point_point")]
    #[doc(alias = "bearing_point_tpoint")]
    pub fn bearing<O: ops::Bearing<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::bearing_of(self.inner(), other) }
    }

    /// Return 1 if a geometry ever contains a temporal geo, 0 if not, and -1 on error.
    ///
    /// Over each operand type `ops::EContains` is implemented for.
    #[doc(alias = "econtains_geo_tgeo")]
    pub fn e_contains<O: ops::EContains<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::e_contains_of(self.inner(), other) }
    }

    /// Return 1 if a geometry ever covers a temporal geo, 0 if not, and -1 on error.
    ///
    /// Over each operand type `ops::ECovers` is implemented for.
    #[doc(alias = "ecovers_geo_tgeo")]
    pub fn e_covers<O: ops::ECovers<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::e_covers_of(self.inner(), other) }
    }

    /// Return 1 if a geometry and a temporal geometry are ever disjoint, 0 if not, and -1 on error.
    ///
    /// Over each operand type `ops::EDisjoint` is implemented for.
    #[doc(alias = "edisjoint_geo_tgeo")]
    pub fn e_disjoint<O: ops::EDisjoint<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::e_disjoint_of(self.inner(), other) }
    }

    /// Return 1 if a geometry and a temporal geo are ever within the given distance, 0 if not, -1 on error.
    ///
    /// Over each operand type `ops::EDwithin` is implemented for.
    #[doc(alias = "edwithin_geo_tgeo")]
    pub fn e_dwithin<O: ops::EDwithin<Geometry>>(
        &self,
        other: O,
        dist: f64,
        spheroid: bool,
    ) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::e_dwithin_of(self.inner(), other, dist, spheroid) }
    }

    /// Return true if a geo is ever equal to a temporal geo.
    ///
    /// Over each operand type `ops::EEqual` is implemented for.
    #[doc(alias = "ever_eq_geo_tgeo")]
    pub fn e_equal<O: ops::EEqual<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::e_equal_of(self.inner(), other) }
    }

    /// Return 1 if a geometry and a temporal geometry ever intersect, 0 if not, and -1 on error.
    ///
    /// Over each operand type `ops::EIntersects` is implemented for.
    #[doc(alias = "eintersects_geo_tgeo")]
    pub fn e_intersects<O: ops::EIntersects<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::e_intersects_of(self.inner(), other) }
    }

    /// Return true if a geo is ever different from a temporal geo.
    ///
    /// Over each operand type `ops::ENotEqual` is implemented for.
    #[doc(alias = "ever_ne_geo_tgeo")]
    pub fn e_not_equal<O: ops::ENotEqual<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::e_not_equal_of(self.inner(), other) }
    }

    /// Return 1 if a geometry and a temporal geometry ever touch, 0 if not, and -1 on error.
    ///
    /// Over each operand type `ops::ETouches` is implemented for.
    #[doc(alias = "etouches_geo_tgeo")]
    #[doc(alias = "etouches_geo_tpoint")]
    pub fn e_touches<O: ops::ETouches<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::e_touches_of(self.inner(), other) }
    }

    /// Return 1 if a geometry ever contains a temporal geo, 0 if not, and -1 on error.
    ///
    /// Over each operand type `ops::EverContains` is implemented for.
    #[doc(alias = "econtains_geo_tgeo")]
    pub fn ever_contains<O: ops::EverContains<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::ever_contains_of(self.inner(), other) }
    }

    /// Return 1 if a geometry ever covers a temporal geo, 0 if not, and -1 on error.
    ///
    /// Over each operand type `ops::EverCovers` is implemented for.
    #[doc(alias = "ecovers_geo_tgeo")]
    pub fn ever_covers<O: ops::EverCovers<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::ever_covers_of(self.inner(), other) }
    }

    /// Return 1 if a geometry and a temporal geometry are ever disjoint, 0 if not, and -1 on error.
    ///
    /// Over each operand type `ops::EverDisjoint` is implemented for.
    #[doc(alias = "edisjoint_geo_tgeo")]
    pub fn ever_disjoint<O: ops::EverDisjoint<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::ever_disjoint_of(self.inner(), other) }
    }

    /// Return 1 if a geometry and a temporal geo are ever within the given distance, 0 if not, -1 on error.
    ///
    /// Over each operand type `ops::EverDwithin` is implemented for.
    #[doc(alias = "edwithin_geo_tgeo")]
    pub fn ever_dwithin<O: ops::EverDwithin<Geometry>>(
        &self,
        other: O,
        dist: f64,
        spheroid: bool,
    ) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::ever_dwithin_of(self.inner(), other, dist, spheroid) }
    }

    /// Return true if a geo is ever equal to a temporal geo.
    ///
    /// Over each operand type `ops::EverEqual` is implemented for.
    #[doc(alias = "ever_eq_geo_tgeo")]
    pub fn ever_equal<O: ops::EverEqual<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::ever_equal_of(self.inner(), other) }
    }

    /// Return 1 if a geometry and a temporal geometry ever intersect, 0 if not, and -1 on error.
    ///
    /// Over each operand type `ops::EverIntersects` is implemented for.
    #[doc(alias = "eintersects_geo_tgeo")]
    pub fn ever_intersects<O: ops::EverIntersects<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::ever_intersects_of(self.inner(), other) }
    }

    /// Return true if a geo is ever different from a temporal geo.
    ///
    /// Over each operand type `ops::EverNotEqual` is implemented for.
    #[doc(alias = "ever_ne_geo_tgeo")]
    pub fn ever_not_equal<O: ops::EverNotEqual<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::ever_not_equal_of(self.inner(), other) }
    }

    /// Return 1 if a geometry and a temporal geometry ever touch, 0 if not, and -1 on error.
    ///
    /// Over each operand type `ops::EverTouches` is implemented for.
    #[doc(alias = "etouches_geo_tgeo")]
    #[doc(alias = "etouches_geo_tpoint")]
    pub fn ever_touches<O: ops::EverTouches<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::ever_touches_of(self.inner(), other) }
    }

    /// Return a temporal Boolean that states whether a geometry contains a temporal geometry.
    ///
    /// Over each operand type `ops::TContains` is implemented for.
    #[doc(alias = "tcontains_geo_tgeo")]
    pub fn t_contains<O: ops::TContains<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::t_contains_of(self.inner(), other) }
    }

    /// Return a temporal Boolean that states whether a geometry covers a temporal geometry.
    ///
    /// Over each operand type `ops::TCovers` is implemented for.
    #[doc(alias = "tcovers_geo_tgeo")]
    pub fn t_covers<O: ops::TCovers<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::t_covers_of(self.inner(), other) }
    }

    /// Return a temporal Boolean that states whether a temporal geo and a geometry are disjoint.
    ///
    /// Over each operand type `ops::TDisjoint` is implemented for.
    #[doc(alias = "tdisjoint_geo_tgeo")]
    pub fn t_disjoint<O: ops::TDisjoint<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::t_disjoint_of(self.inner(), other) }
    }

    /// Return a temporal Boolean that states whether a temporal geo and a geometry are within a distance.
    ///
    /// Over each operand type `ops::TDwithin` is implemented for.
    #[doc(alias = "tdwithin_geo_tgeo")]
    pub fn t_dwithin<O: ops::TDwithin<Geometry>>(
        &self,
        other: O,
        dist: f64,
        spheroid: bool,
    ) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::t_dwithin_of(self.inner(), other, dist, spheroid) }
    }

    /// Return the temporal equality of a geo and a temporal geo.
    ///
    /// Over each operand type `ops::TEqual` is implemented for.
    #[doc(alias = "teq_geo_tgeo")]
    pub fn t_equal<O: ops::TEqual<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::t_equal_of(self.inner(), other) }
    }

    /// Return a temporal Boolean that states whether a temporal geo and a geometry intersect.
    ///
    /// Over each operand type `ops::TIntersects` is implemented for.
    #[doc(alias = "tintersects_geo_tgeo")]
    pub fn t_intersects<O: ops::TIntersects<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::t_intersects_of(self.inner(), other) }
    }

    /// Return the temporal inequality of a geo and a temporal geo.
    ///
    /// Over each operand type `ops::TNotEqual` is implemented for.
    #[doc(alias = "tne_geo_tgeo")]
    pub fn t_not_equal<O: ops::TNotEqual<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::t_not_equal_of(self.inner(), other) }
    }

    /// Return a temporal Boolean that states whether a geometry touches a temporal geo.
    ///
    /// Over each operand type `ops::TTouches` is implemented for.
    #[doc(alias = "ttouches_geo_tgeo")]
    pub fn t_touches<O: ops::TTouches<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::t_touches_of(self.inner(), other) }
    }

    /// Return a temporal Boolean that states whether a geometry contains a temporal geometry.
    ///
    /// Over each operand type `ops::TemporalContains` is implemented for.
    #[doc(alias = "tcontains_geo_tgeo")]
    pub fn temporal_contains<O: ops::TemporalContains<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::temporal_contains_of(self.inner(), other) }
    }

    /// Return a temporal Boolean that states whether a geometry covers a temporal geometry.
    ///
    /// Over each operand type `ops::TemporalCovers` is implemented for.
    #[doc(alias = "tcovers_geo_tgeo")]
    pub fn temporal_covers<O: ops::TemporalCovers<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::temporal_covers_of(self.inner(), other) }
    }

    /// Return a temporal Boolean that states whether a temporal geo and a geometry are disjoint.
    ///
    /// Over each operand type `ops::TemporalDisjoint` is implemented for.
    #[doc(alias = "tdisjoint_geo_tgeo")]
    pub fn temporal_disjoint<O: ops::TemporalDisjoint<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::temporal_disjoint_of(self.inner(), other) }
    }

    /// Return a temporal Boolean that states whether a temporal geo and a geometry are within a distance.
    ///
    /// Over each operand type `ops::TemporalDwithin` is implemented for.
    #[doc(alias = "tdwithin_geo_tgeo")]
    pub fn temporal_dwithin<O: ops::TemporalDwithin<Geometry>>(
        &self,
        other: O,
        dist: f64,
        spheroid: bool,
    ) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::temporal_dwithin_of(self.inner(), other, dist, spheroid) }
    }

    /// Return the temporal equality of a geo and a temporal geo.
    ///
    /// Over each operand type `ops::TemporalEqual` is implemented for.
    #[doc(alias = "teq_geo_tgeo")]
    pub fn temporal_equal<O: ops::TemporalEqual<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::temporal_equal_of(self.inner(), other) }
    }

    /// Return a temporal Boolean that states whether a temporal geo and a geometry intersect.
    ///
    /// Over each operand type `ops::TemporalIntersects` is implemented for.
    #[doc(alias = "tintersects_geo_tgeo")]
    pub fn temporal_intersects<O: ops::TemporalIntersects<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::temporal_intersects_of(self.inner(), other) }
    }

    /// Return the temporal inequality of a geo and a temporal geo.
    ///
    /// Over each operand type `ops::TemporalNotEqual` is implemented for.
    #[doc(alias = "tne_geo_tgeo")]
    pub fn temporal_not_equal<O: ops::TemporalNotEqual<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::temporal_not_equal_of(self.inner(), other) }
    }

    /// Return a temporal Boolean that states whether a geometry touches a temporal geo.
    ///
    /// Over each operand type `ops::TemporalTouches` is implemented for.
    #[doc(alias = "ttouches_geo_tgeo")]
    pub fn temporal_touches<O: ops::TemporalTouches<Geometry>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::temporal_touches_of(self.inner(), other) }
    }
}

impl crate::call::FromPtr for Geometry {
    type C = meos_sys::GSERIALIZED;
    fn from_ptr(ptr: *mut meos_sys::GSERIALIZED) -> Self {
        Self::from_inner(ptr)
    }
}

impl Clone for Geometry {
    fn clone(&self) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::geo_copy(self.inner())) })
    }
}
