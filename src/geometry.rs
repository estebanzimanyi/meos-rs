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

//! The geometries and geographies of MEOS: the texts, comparison and conversions of the
//! classes `Geometry` and `Geography`, whose members tools/objectgen.py generates, and the
//! trait both implement. The crate links no geometry library: a value is the one MEOS
//! holds, and another library exchanges it as text, WKB or `GeoJSON`.

use crate::{errors::ParseError, generated::Geography, generated::Geometry, utils::Owned};

/// A geometry or a geography, the class `Geo` of the catalog: what the temporal types take
/// and answer as the value of their kind, as each class of cells.rs `#impl_cell` defines has
/// its `inner` and `from_inner`.
pub trait Geo: Clone + PartialEq + std::fmt::Debug + Sized {
    /// The value MEOS reads.
    fn inner(&self) -> *const meos_sys::GSERIALIZED;

    /// The value owning `inner`, which MEOS allocated.
    ///
    /// # Panics
    /// On a null pointer.
    fn from_inner(inner: *mut meos_sys::GSERIALIZED) -> Self;

    /// The union of the values, or `None` of no value.
    fn array_union(values: &[Self]) -> Option<Self>;
}

/// The pointers of the values, the array MEOS reads and leaves as it is.
fn pointers<G: Geo>(values: &[G]) -> Vec<*mut meos_sys::GSERIALIZED> {
    values.iter().map(|value| value.inner().cast_mut()).collect()
}

/// The set of the values, which holds copies of them.
pub(crate) fn geoset<G: Geo>(values: &[G]) -> Owned<meos_sys::Set> {
    let mut array = pointers(values);
    Owned::new(unsafe { meos_call!(meos_sys::geoset_make(array.as_mut_ptr(), values.len() as i32)) })
}

/// Implements `Geo` and the standard traits of a class whose text MEOS reads with `$input`
/// and whose values its own `array_union` unites, as `#impl_cell` does for a cell type.
macro_rules! impl_geo {
    ($name:ident, $input:ident) => {
        impl Geo for $name {
            fn inner(&self) -> *const meos_sys::GSERIALIZED {
                $name::inner(self)
            }

            fn from_inner(inner: *mut meos_sys::GSERIALIZED) -> Self {
                $name::from_inner(inner)
            }

            fn array_union(values: &[Self]) -> Option<Self> {
                if values.is_empty() {
                    return None;
                }
                $name::array_union(&values.iter().collect::<Vec<_>>())
            }
        }

        impl std::str::FromStr for $name {
            type Err = ParseError;

            /// Reads a value from its WKT, its EWKT, its hex-encoded EWKB or its `GeoJSON`.
            fn from_str(string: &str) -> Result<Self, Self::Err> {
                crate::read_text(string, |text| unsafe { meos_sys::$input(text, -1) }).map(Self::from_inner)
            }
        }

        /// Writes the value as its EWKT, with the decimal digits of the format's precision.
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                crate::utils::write_meos_text(f, |digits, size| unsafe {
                    meos_sys::geo_as_ewkt(self.inner(), digits, size)
                })
            }
        }

        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                std::fmt::Display::fmt(self, f)
            }
        }

        /// Two values are equal where they have the same SRID, type and vertices in the same
        /// order; the member `equals` compares the points they cover.
        impl PartialEq for $name {
            fn eq(&self, other: &Self) -> bool {
                unsafe { meos_call!(meos_sys::geo_same(self.inner(), other.inner())) }
            }
        }
    };
}

impl_geo!(Geometry, geom_in);
impl_geo!(Geography, geog_in);

/// The geography of a geometry with longitudes and latitudes.
impl From<&Geometry> for Geography {
    fn from(geometry: &Geometry) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::geom_to_geog(geometry.inner())) })
    }
}

/// The geometry of the longitudes and latitudes of a geography.
impl From<&Geography> for Geometry {
    fn from(geography: &Geography) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::geog_to_geom(geography.inner())) })
    }
}

#[cfg(test)]
#[serial_test::serial]
mod tests {
    use crate::{Geography, Geometry, TGeogPoint, Temporal, WKBVariant};

    #[test]
    fn a_geometry_reads_back_each_form_it_writes() {
        let point: Geometry = "SRID=4326;POINT(4.35 50.85)".parse().unwrap();
        assert_eq!(point.to_string(), "SRID=4326;POINT(4.35 50.85)");
        assert_eq!(point.to_string().parse::<Geometry>().unwrap(), point);
        assert_eq!(point.as_hexewkb(WKBVariant::none()).parse::<Geometry>().unwrap(), point);
        assert_eq!(Geometry::from_ewkb(&point.as_ewkb(WKBVariant::none()), 0).unwrap(), point);
    }

    #[test]
    fn the_geojson_of_a_geometry_names_the_system_its_options_ask_for() {
        let point: Geometry = "SRID=3857;POINT(1 2)".parse().unwrap();
        assert_eq!(point.as_geo_json(0, 6, None), r#"{"type":"Point","coordinates":[1,2]}"#);
        assert!(point.as_geo_json(2, 6, None).contains(r#""name":"EPSG:3857""#));
        assert!(point.as_geo_json(0, 6, Some("mercator")).contains(r#""name":"mercator""#));
    }

    #[test]
    fn values_that_meet_intersect_and_the_others_are_disjoint() {
        let square: Geometry = "POLYGON((0 0,0 2,2 2,2 0,0 0))".parse().unwrap();
        let (inside, outside) = ("POINT(1 1)".parse().unwrap(), "POINT(3 3)".parse().unwrap());
        assert!(square.intersects(&inside, true) && !square.disjoint(&inside, true));
        assert!(square.disjoint(&outside, true) && !square.intersects(&outside, true));
        let (brussels, ghent): (Geography, Geography) =
            ("POINT(4.35 50.85)".parse().unwrap(), "POINT(3.72 51.05)".parse().unwrap());
        assert!(brussels.intersects(&brussels, true) && brussels.disjoint(&ghent, true));
    }

    #[test]
    fn a_text_meos_cannot_read_is_an_error() {
        assert!("POINT(1".parse::<Geometry>().is_err());
        assert!("garbage".parse::<Geography>().is_err());
    }

    #[test]
    fn equality_compares_the_srid_and_the_vertices() {
        let plain: Geometry = "POINT(1 1)".parse().unwrap();
        let mercator: Geometry = "SRID=3857;POINT(1 1)".parse().unwrap();
        assert_eq!(plain, plain.clone());
        assert_ne!(plain, mercator);
    }

    #[test]
    fn a_geography_is_the_value_of_a_geodetic_type() {
        let brussels: Geography = "POINT(4.35 50.85)".parse().unwrap();
        let trip: TGeogPoint = "POINT(4.35 50.85)@2001-01-01".parse().unwrap();
        assert_eq!(trip.start_value(), brussels);
        assert_eq!(Geography::from(&Geometry::from(&brussels)), brussels);
    }
}
