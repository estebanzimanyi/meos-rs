# This MobilityDB code is provided under The PostgreSQL License.
# Copyright (c) 2020-2026, Université libre de Bruxelles and MobilityDB
# contributors
#
# Permission to use, copy, modify, and distribute this software and its
# documentation for any purpose, without fee, and without a written
# agreement is hereby granted, provided that the above copyright notice and
# this paragraph and the following two paragraphs appear in all copies.
#
# IN NO EVENT SHALL UNIVERSITE LIBRE DE BRUXELLES BE LIABLE TO ANY PARTY FOR
# DIRECT, INDIRECT, SPECIAL, INCIDENTAL, OR CONSEQUENTIAL DAMAGES, INCLUDING
# LOST PROFITS, ARISING OUT OF THE USE OF THIS SOFTWARE AND ITS DOCUMENTATION,
# EVEN IF UNIVERSITE LIBRE DE BRUXELLES HAS BEEN ADVISED OF THE POSSIBILITY
# OF SUCH DAMAGE.
#
# UNIVERSITE LIBRE DE BRUXELLES SPECIFICALLY DISCLAIMS ANY WARRANTIES,
# INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY
# AND FITNESS FOR A PARTICULAR PURPOSE. THE SOFTWARE PROVIDED HEREUNDER IS ON
# AN "AS IS" BASIS, AND UNIVERSITE LIBRE DE BRUXELLES HAS NO OBLIGATIONS TO
# PROVIDE MAINTENANCE, SUPPORT, UPDATES, ENHANCEMENTS, OR MODIFICATIONS.

"""The rules of tools/objectgen.py, each over a catalog entry of its kind.

Each test gives the generator's own #Model and #Generator one member of a class of a
small catalog, written in the catalog's own fields, and states the line of `methods!`
#emit_method writes for it, or the reason #method leaves it out; PyMEOS tests its class
generator the same way, calling the generator rather than restating it
(tests/test_oo_codegen_coverage.py, #GeneratedClasses). CI checks the committed layer
against the generator's output over the whole catalog; these tests state each rule alone.

    python3 -m unittest tools/test_objectgen.py
"""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True  # no tools/__pycache__ beside the committed sources
import objectgen  # noqa: E402  (the generator, found through the path set above)


def param(name, canonical):
    """A parameter of a catalog function (`functions[].params[]`)."""
    return {"name": name, "canonical": canonical}


def function(name, ret, params, sql, shape=None):
    """A catalog function (`functions[]`) its caller owns the answer of."""
    f = {"name": name, "returnType": {"canonical": ret}, "params": params,
         "sqlSignatures": sql, "ownership": "caller", "doc": f"The doc of {name}."}
    if shape:
        f["shape"] = shape
    return f


def catalog(functions):
    """A catalog of one family (Span) and its concrete class FloatSpan, as #Model reads one."""
    return {
        "functions": functions,
        "enums": [],
        "macros": [],
        "objectModel": {
            "classes": {"FloatSpan": {"cType": "Span", "methods": []}},
            # Each family of #FAMILIES, Span holding FloatSpan and the others empty.
            "companions": {"Collection": {"nodes": dict(
                {family: {"kind": "abstract", "children": []} for family in objectgen.FAMILIES},
                Span={"kind": "abstract", "children": ["FloatSpan"]},
                FloatSpan={"kind": "leaf", "parent": "Span"},
            )}},
            "lattice": {},
            "axes": {"subtype": {"values": []}},
        },
    }


def generate(f, **entry):
    """The generator over a catalog of `f`, and the method #method makes of the member
    `entry` of FloatSpan."""
    gen = objectgen.Generator(objectgen.Model(catalog([f]), {f["name"]}))
    return gen, gen.method("FloatSpan", dict({"function": f["name"]}, **entry))


SELF = param("s", "const Span *")


class Lines(unittest.TestCase):
    """The line of `methods!` each rule writes."""

    def line(self, f, **entry):
        gen, meth = generate(f, **entry)
        self.assertIsNotNone(meth, gen.ledger)
        return gen.emit_method(meth).splitlines()[-1]

    def test_scalars_pass_as_their_c_type(self):
        f = function("floatspan_shift_scale", "Span *",
                     [SELF, param("shift", "double"), param("haswidth", "bool")],
                     [{"args": ["floatspan", "float", "boolean"], "ret": "floatspan"}])
        self.assertEqual(
            self.line(f, ooName="shiftScale"),
            "fn shift_scale(&self, shift: impl Into<f64>, haswidth: impl Into<bool>) -> FloatSpan"
            " = floatspan_shift_scale(self.inner(), Into::<f64>::into(shift), Into::<bool>::into(haswidth));")

    def test_a_text_of_its_size_is_read_sized(self):
        f = function("span_as_hexwkb", "char *",
                     [SELF, param("variant", "uint8_t"), param("size_out", "size_t *")],
                     [{"args": ["floatspan", "integer"], "ret": "text"}],
                     {"outParams": ["size_out"]})
        self.assertEqual(
            self.line(f, ooName="asHexWKB"),
            "fn as_hexwkb(&self, variant: impl Into<u8>) -> String"
            " = span_as_hexwkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];")

    def test_a_reader_answers_a_parse_error(self):
        f = function("floatspan_in", "Span *", [param("str", "const char *")],
                     [{"args": ["cstring"], "ret": "floatspan"}])
        self.assertEqual(
            self.line(f, ooName="in", role="constructor"),
            "fn in_(str: &str) -> Result<FloatSpan, ParseError> = floatspan_in(str) [read str];")

    def test_the_catalog_test_of_no_answer(self):
        f = function("nad_floatspan_floatspan", "double", [SELF, param("t", "const Span *")],
                     [{"args": ["floatspan", "floatspan"], "ret": "float"}],
                     {"nullableResult": "if (result == DBL_MAX)", "noAnswerTest": "max"})
        self.assertEqual(
            self.line(f, ooName="nad"),
            "fn nad(&self, t: &FloatSpan) -> Option<f64>"
            " = nad_floatspan_floatspan(self.inner(), t.inner()) [no_answer];")

    def test_the_sentinel_of_the_pg_wrapper(self):
        f = function("distance_floatspan_floatspan", "double", [SELF, param("t", "const Span *")],
                     [{"args": ["floatspan", "floatspan"], "ret": "float"}],
                     {"nullableResult": "if (result == DBL_MAX)"})
        self.assertEqual(
            self.line(f, ooName="distance"),
            "fn distance(&self, t: &FloatSpan) -> Option<f64>"
            " = distance_floatspan_floatspan(self.inner(), t.inner()) [unless_max];")

    def test_a_value_written_to_its_out_parameter(self):
        f = function("floatspan_value_n", "bool",
                     [SELF, param("n", "int"), param("result", "double *")],
                     [{"args": ["floatspan", "integer"], "ret": "float"}],
                     {"outParams": ["result"], "nullableResult": "if (! found)"})
        self.assertEqual(
            self.line(f, ooName="valueN"),
            "fn value_n(&self, n: impl Into<i32>) -> Option<f64>"
            " = floatspan_value_n(self.inner(), Into::<i32>::into(n), &raw mut result) [found result];")

    def test_a_block_of_values_of_a_class(self):
        f = function("floatspan_bins", "Span *",
                     [SELF, param("vsize", "double"), param("count", "int *")],
                     [{"args": ["floatspan", "float"], "ret": "floatspan[]"}],
                     {"outParams": ["count"], "arrayReturn": {"element": {"canonical": "Span"}}})
        gen, meth = generate(f, ooName="bins")
        self.assertEqual(
            gen.emit_method(meth).splitlines()[-1],
            "fn bins(&self, vsize: impl Into<f64>) -> Vec<FloatSpan>"
            " = floatspan_bins(self.inner(), Into::<f64>::into(vsize), &raw mut count) [block count];")
        self.assertEqual(gen.blocks, {"FloatSpan"})

    def test_an_element_that_may_be_null_is_an_option(self):
        for nullable, expected in ((True, "&[Option<&str>]"), (False, "&[&str]")):
            keys = dict(param("keys", "text **"), nullableElements=nullable)
            f = function("floatspan_keys", "bool", [SELF, keys, param("count", "int")],
                         [{"args": ["floatspan", "text[]"], "ret": "boolean"}],
                         {"inputArrays": [{"param": "keys", "element": {"canonical": "text *"},
                                           "lengthFrom": {"kind": "param", "name": "count"}}]})
            self.assertEqual(
                self.line(f, ooName="keys"),
                f"fn keys(&self, keys: {expected}) -> bool = floatspan_keys(self.inner(), keys, keys.len());")

    def arrays(self, sql, **entry):
        """The generator and the method of a function filling an array beside the one it
        answers, as #test_a_block_of_values_of_a_class builds its own."""
        return generate(
            function("floatspan_coords", "double *",
                     [SELF, param("ycoords", "double **"), param("count", "int *")],
                     sql, {"outParams": ["ycoords", "count"], "outputArrays": [{"param": "ycoords"}],
                           "arrayReturn": {"element": {"canonical": "double"}}}),
            ooName="coords", **entry)

    def test_the_arrays_filled_beside_the_answered_one_follow_it(self):
        gen, meth = self.arrays([])
        self.assertEqual(
            gen.emit_method(meth).splitlines()[-1],
            "fn coords(&self) -> (Vec<f64>, Vec<f64>) = floatspan_coords(self.inner(), &raw mut ycoords,"
            " &raw mut count) [arrays count answered ycoords => (answered, ycoords)];")

    def test_the_arrays_a_record_names_are_its_fields(self):
        gen, meth = self.arrays([], record={"name": "Coords", "fields": [
            {"name": "xcoords", "result": True}, {"name": "ycoords", "param": "ycoords"}]})
        self.assertEqual(
            gen.emit_method(meth).splitlines()[-1],
            "fn coords(&self) -> Coords = floatspan_coords(self.inner(), &raw mut ycoords, &raw mut count)"
            " [arrays count answered ycoords => Coords { xcoords: answered, ycoords }];")
        self.assertEqual(gen.records, {"Coords": [("xcoords", "Vec<f64>"), ("ycoords", "Vec<f64>")]})

    def test_an_array_flagging_absent_elements_makes_them_none(self):
        gen, meth = self.arrays([{"args": ["floatspan"], "ret": "float[]", "arrayShape": {"nulls": "ycoords"}}])
        self.assertEqual(
            gen.emit_method(meth).splitlines()[-1],
            "fn coords(&self) -> Vec<Option<f64>> = floatspan_coords(self.inner(), &raw mut ycoords,"
            " &raw mut count) [flagged count ycoords];")

    def test_a_geometry_is_a_geometry_of_the_class_its_sql_type_names(self):
        # One C type, told apart by the SQL type with its modifier left out.
        for sql, cls in (("geometry(Point)", "Geometry"), ("geography", "Geography")):
            f = function("floatspan_geo", "GSERIALIZED *", [SELF, param("gs", "const GSERIALIZED *")],
                         [{"args": ["floatspan", sql], "ret": sql}], {"nullableResult": "if (! result)"})
            self.assertEqual(
                self.line(f, ooName="geo"),
                f"fn geo(&self, gs: &{cls}) -> Option<{cls}> = floatspan_geo(self.inner(), gs.inner());")

    def test_a_member_named_from_a_format_reads_it(self):
        f = function("floatspan_from_text", "Span *", [param("wkt", "const char *")],
                     [{"args": ["text"], "ret": "floatspan"}])
        self.assertEqual(
            self.line(f, ooName="fromText", role="accessor", scope="companion"),
            "fn from_text(wkt: &str) -> Result<FloatSpan, ParseError> = floatspan_from_text(wkt) [read wkt];")

    def test_the_arguments_after_an_operand_are_its_method_s(self):
        f = function("floatspan_near", "bool", [SELF, param("t", "const Span *"), param("dist", "double")],
                     [{"args": ["floatspan", "floatspan", "float"], "ret": "boolean"}])
        gen, meth = generate(f, ooName="near", role="operator", otherClass="FloatSpan")
        self.assertIsNotNone(meth, gen.ledger)
        self.assertEqual((meth.operand, [n for n, _t in meth.extra]), (("t", "&FloatSpan"), ["dist"]))

    def test_an_array_of_two_dimensions_is_rows_of_values_that_may_be_absent(self):
        f = function("floatspan_set", "bool",
                     [SELF, param("values", "const double *"), param("nulls", "const bool *"),
                      param("rows", "int"), param("cols", "int")],
                     [{"args": ["floatspan", "float[]"], "ret": "boolean", "inputShape": {"values": {
                         "values": "values", "nulls": "nulls", "rows": "rows", "columns": "cols"}}}])
        self.assertEqual(
            self.line(f, ooName="set"),
            "fn set(&self, values: &[&[Option<f64>]]) -> bool = floatspan_set(self.inner(),"
            " crate::call::block_values(values, Default::default()), crate::call::block_absent(values),"
            " crate::call::block_rows(values), crate::call::block_columns(values));")

    def test_an_argument_takes_the_sql_type_the_catalog_pairs_it_with(self):
        f = function("span_ever", "bool", [param("val", "double"), param("band", "int"), param("s", "const Span *")],
                     [{"args": ["float", "floatspan", "integer"], "ret": "boolean"}],
                     {"sqlArgParams": ["val", "s", "band"]})
        self.assertEqual(
            self.line(f, ooName="ever", role="predicate", scope="companion"),
            "fn ever(val: impl Into<f64>, band: impl Into<i32>, s: &FloatSpan) -> bool ="
            " span_ever(Into::<f64>::into(val), Into::<i32>::into(band), s.inner());")

    def test_a_text_that_may_be_null_is_an_option(self):
        f = function("floatspan_as_json", "bool", [SELF, param("maxdd", "int"), param("srs", "const char *")],
                     [{"args": ["floatspan", "integer"], "ret": "boolean"}],
                     {"boundArgs": {"srs": "NULL"}, "nullable": ["srs"]})
        self.assertEqual(
            self.line(f, ooName="asJson"),
            "fn as_json(&self, maxdd: impl Into<i32>, srs: Option<&str>) -> bool ="
            " floatspan_as_json(self.inner(), Into::<i32>::into(maxdd), srs);")

    def test_an_argument_every_form_binds_is_no_sql_argument(self):
        f = function("span_meets", "bool", [SELF, param("s2", "const Span *"), param("strict", "bool")],
                     [{"args": ["floatspan", "floatspan"], "ret": "boolean"}], {"boundArgs": {"strict": "true"}})
        self.assertEqual(
            self.line(f, ooName="meets"),
            "fn meets(&self, s2: &FloatSpan, strict: impl Into<bool>) -> bool ="
            " span_meets(self.inner(), s2.inner(), Into::<bool>::into(strict));")

    def test_an_array_of_values_of_a_class_is_a_slice_of_them(self):
        shape = {"inputArrays": [{"param": "spans", "element": {"canonical": "const Span"},
                                  "lengthFrom": {"kind": "param", "name": "count"}}]}
        f = function("span_covers", "bool", [param("spans", "const Span *"), param("count", "int")],
                     [{"args": ["floatspan[]"], "ret": "boolean"}], shape)
        self.assertEqual(
            self.line(f, ooName="covers", role="predicate", scope="companion"),
            "fn covers(spans: &[&FloatSpan]) -> bool ="
            " span_covers(crate::call::copies(spans.iter().map(|v| v.inner())), spans.len());")

    def test_the_rows_of_a_struct_are_records_of_the_sql_columns(self):
        f = function("floatspan_cells", "Cell *", [SELF, param("count", "int *")],
                     [{"args": ["floatspan"], "ret": "cell", "columns": [
                         {"name": "geom", "type": "geometry", "field": "gs", "from": "return"},
                         {"name": "val", "type": "float", "field": "val", "from": "return"}]}],
                     {"outParams": ["count"], "arrayReturn": {"element": {"canonical": "Cell"}}})
        idl = catalog([dict(f, releasedBy="cell_free")])
        idl["structs"] = [{"name": "Cell", "fields": [param("gs", "GSERIALIZED *"), param("val", "double")]}]
        gen = objectgen.Generator(objectgen.Model(idl, {f["name"]}))
        meth = gen.method("FloatSpan", {"function": f["name"], "ooName": "cells"})
        self.assertIsNotNone(meth, gen.ledger)
        self.assertEqual(
            gen.emit_method(meth).splitlines()[-1],
            "fn cells(&self) -> Vec<Cell> = floatspan_cells(self.inner(), &raw mut count) [rows count"
            " cell_free(count) row => Cell { geom: crate::call::read_geometry(row.gs), val: row.val }];")
        self.assertEqual(gen.records, {"Cell": [("geom", "Geometry"), ("val", "f64")]})


class Bound(unittest.TestCase):
    """The value of an argument an SQL signature binds, typed as its C parameter."""

    def setUp(self):
        self.gen = objectgen.Generator(objectgen.Model(catalog([]), set()))

    def test_a_number_takes_the_type_of_its_c_scalar(self):
        self.assertEqual(self.gen.bound_value("int", "15", True), "15_i32")
        self.assertEqual(self.gen.bound_value("double", "0", True), "0.0_f64")

    def test_a_null_pointer_takes_its_c_type(self):
        self.assertEqual(self.gen.bound_value("Span *", "NULL", True), "std::ptr::null::<meos_sys::Span>()")


class LeftOut(unittest.TestCase):
    """A member no rule reads goes to the ledger with the reason."""

    def test_an_argument_no_rule_reads(self):
        f = function("floatspan_odd", "bool", [SELF, param("cb", "void (*)(int)")],
                     [{"args": ["floatspan", "internal"], "ret": "boolean"}])
        gen, meth = generate(f, ooName="odd")
        self.assertIsNone(meth)
        self.assertEqual(gen.ledger, [("FloatSpan.odd floatspan_odd", "argument cb (void (*)(int)) has no rule")])


if __name__ == "__main__":
    unittest.main()
