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

//! The type rules of a call into MEOS, written once: how a Rust argument becomes the C
//! argument of a MEOS function (`Arg`, then `Pass`), and how the C answer becomes the
//! Rust answer of a method (`Answer` and its kin). The compiler picks each rule from the
//! Rust type of the argument or the answer and from bindgen's signature of the C function,
//! so a method whose types do not fit its function does not compile.
//!
//! `meos!` makes a call with these rules, and `methods!` writes a method around each call:
//! the object layer (`src/generated`, written by tools/objectgen.py from the catalog) is one
//! `methods!` line per member.

use crate::utils::{self, Owned};
use chrono::{DateTime, NaiveDate, TimeDelta, Utc};
use std::ffi::{c_char, CString};

/// A Rust argument of a MEOS call, held for the length of the call: a value MEOS reads
/// through a pointer (a text, an interval, the times of an array) is made here and freed
/// once the call has returned. It generalizes `#MeosArg` of utils.rs, whose one argument
/// type cannot choose between the C types a string passes as (a C string or a `text`).
pub(crate) trait Arg {
    /// The value the argument is held as during the call.
    type Held;
    /// Make the value the call reads.
    fn hold(self) -> Self::Held;
}

/// The C argument a held value passes as, `C` being the type bindgen gives the parameter,
/// as `#MeosArg`'s `as_arg` answers it.
pub(crate) trait Pass<C> {
    /// The C argument.
    fn pass(&self) -> C;
}

macro_rules! by_value {
    ($($t:ty),*) => {$(
        impl Arg for $t {
            type Held = $t;
            fn hold(self) -> $t {
                self
            }
        }
        impl Pass<$t> for $t {
            fn pass(&self) -> $t {
                *self
            }
        }
    )*};
}

by_value!(bool, f32, f64, i8, i16, i32, i64, u8, u16, u32, u64);

/// A length MEOS reads as a `size_t`, an `int` or a `uint32_t`.
impl Arg for usize {
    type Held = usize;
    fn hold(self) -> usize {
        self
    }
}

impl Pass<usize> for usize {
    fn pass(&self) -> usize {
        *self
    }
}

impl Pass<i32> for usize {
    fn pass(&self) -> i32 {
        i32::try_from(*self).expect("MEOS reads at most i32::MAX values")
    }
}

impl Pass<u32> for usize {
    fn pass(&self) -> u32 {
        u32::try_from(*self).expect("MEOS reads at most u32::MAX values")
    }
}

impl<T> Arg for *const T {
    type Held = *const T;
    fn hold(self) -> *const T {
        self
    }
}

impl<T> Pass<*const T> for *const T {
    fn pass(&self) -> *const T {
        *self
    }
}

impl<T> Arg for *mut T {
    type Held = *mut T;
    fn hold(self) -> *mut T {
        self
    }
}

impl<T> Pass<*mut T> for *mut T {
    fn pass(&self) -> *mut T {
        *self
    }
}

/// An instant: the `TimestampTz` MEOS states it as, through `#to_meos_timestamp`.
impl Arg for DateTime<Utc> {
    type Held = meos_sys::TimestampTz;
    fn hold(self) -> meos_sys::TimestampTz {
        utils::to_meos_timestamp(&self)
    }
}

/// A date: the `DateADT` MEOS states it as, through `#to_meos_date`.
impl Arg for NaiveDate {
    type Held = meos_sys::DateADT;
    fn hold(self) -> meos_sys::DateADT {
        utils::to_meos_date(self)
    }
}

/// A duration: the `Interval` MEOS reads through a pointer, made by `#create_interval`.
impl Arg for TimeDelta {
    type Held = meos_sys::Interval;
    fn hold(self) -> meos_sys::Interval {
        utils::create_interval(self)
    }
}

impl Pass<*const meos_sys::Interval> for meos_sys::Interval {
    fn pass(&self) -> *const meos_sys::Interval {
        self
    }
}

/// A string: a C string, or a MEOS `text` made by `#to_ctext`, whichever the function reads.
pub(crate) struct Str {
    cstring: CString,
    text: Owned<meos_sys::text>,
}

impl Arg for &str {
    type Held = Str;
    fn hold(self) -> Str {
        Str {
            cstring: CString::new(self).expect("a C string holds no NUL"),
            text: utils::to_ctext(self),
        }
    }
}

impl Pass<*const c_char> for Str {
    fn pass(&self) -> *const c_char {
        self.cstring.as_ptr()
    }
}

impl Pass<*const meos_sys::text> for Str {
    fn pass(&self) -> *const meos_sys::text {
        self.text.as_ptr()
    }
}

impl Pass<*mut meos_sys::text> for Str {
    fn pass(&self) -> *mut meos_sys::text {
        self.text.as_ptr()
    }
}

/// The values of an array MEOS reads, each the C value it states.
macro_rules! slice_by_value {
    ($($t:ty),*) => {$(
        impl<'a> Arg for &'a [$t] {
            type Held = &'a [$t];
            fn hold(self) -> &'a [$t] {
                self
            }
        }
        impl Pass<*const $t> for &[$t] {
            fn pass(&self) -> *const $t {
                self.as_ptr()
            }
        }
    )*};
}

slice_by_value!(bool, f32, f64, i8, i16, i32, i64, u8, u16, u32, u64);

/// The instants of an array, each through `#to_meos_timestamp`.
pub(crate) struct Times(Vec<meos_sys::TimestampTz>);

impl Arg for &[DateTime<Utc>] {
    type Held = Times;
    fn hold(self) -> Times {
        Times(self.iter().map(utils::to_meos_timestamp).collect())
    }
}

impl Pass<*const meos_sys::TimestampTz> for Times {
    fn pass(&self) -> *const meos_sys::TimestampTz {
        self.0.as_ptr()
    }
}

/// The dates of an array, each through `#to_meos_date`.
pub(crate) struct Dates(Vec<meos_sys::DateADT>);

impl Arg for &[NaiveDate] {
    type Held = Dates;
    fn hold(self) -> Dates {
        Dates(self.iter().map(|&d| utils::to_meos_date(d)).collect())
    }
}

impl Pass<*const meos_sys::DateADT> for Dates {
    fn pass(&self) -> *const meos_sys::DateADT {
        self.0.as_ptr()
    }
}

/// The texts of an array, each made for the call by `#to_ctext`: the set MEOS makes holds
/// copies.
pub(crate) struct Texts {
    _texts: Vec<Owned<meos_sys::text>>,
    ptrs: Vec<*mut meos_sys::text>,
}

impl Arg for &[&str] {
    type Held = Texts;
    fn hold(self) -> Texts {
        let texts: Vec<_> = self.iter().map(|v| utils::to_ctext(v)).collect();
        let ptrs = texts.iter().map(Owned::as_ptr).collect();
        Texts {
            _texts: texts,
            ptrs,
        }
    }
}

/// A text that may be absent (`nullable` of the catalog), a null pointer where it is.
impl Arg for Option<&str> {
    type Held = Option<Str>;
    fn hold(self) -> Option<Str> {
        self.map(Arg::hold)
    }
}

impl<T> Pass<*const T> for Option<Str>
where
    Str: Pass<*const T>,
{
    fn pass(&self) -> *const T {
        self.as_ref().map_or(std::ptr::null(), Pass::pass)
    }
}

/// The texts of an array whose elements may be absent (`nullableElements` of the catalog:
/// the keys of `jsonbset_delete_array`), an absent one a null pointer, as SQL passes a NULL.
impl Arg for &[Option<&str>] {
    type Held = Texts;
    fn hold(self) -> Texts {
        let texts: Vec<_> = self.iter().map(|v| v.map(utils::to_ctext)).collect();
        let ptrs = texts.iter().map(|t| t.as_ref().map_or(std::ptr::null_mut(), Owned::as_ptr)).collect();
        Texts {
            _texts: texts.into_iter().flatten().collect(),
            ptrs,
        }
    }
}

impl Pass<*mut *mut meos_sys::text> for Texts {
    fn pass(&self) -> *mut *mut meos_sys::text {
        self.ptrs.as_ptr().cast_mut()
    }
}

impl<T> Pass<*const T> for Owned<T> {
    fn pass(&self) -> *const T {
        self.as_ptr()
    }
}

/// A value of a class of the layer, owning the MEOS value its pointer `C` points to, as each
/// class's `#from_inner` makes it.
pub(crate) trait FromPtr: Sized {
    /// The C type of the value.
    type C;
    /// The value owning `ptr`, a value MEOS allocated.
    fn from_ptr(ptr: *mut Self::C) -> Self;
}

/// The temporal type `$t` of a family and its instant, sequence and sequence-set structs as
/// values of their pointers: the type through `#factory`, which answers the struct of the
/// subtype MEOS gives, and each struct through its `from_inner`.
macro_rules! temporal_from_ptr {
    ($t:ty; $inst:ty, $seq:ty, $seqset:ty) => {
        impl $crate::call::FromPtr for $t {
            type C = meos_sys::Temporal;
            fn from_ptr(ptr: *mut meos_sys::Temporal) -> Self {
                $crate::factory::<$t>(ptr)
            }
        }
        impl $crate::call::FromPtr for $inst {
            type C = meos_sys::TInstant;
            fn from_ptr(ptr: *mut meos_sys::TInstant) -> Self {
                <$inst as $crate::TInstant>::from_inner(ptr)
            }
        }
        impl $crate::call::FromPtr for $seq {
            type C = meos_sys::TSequence;
            fn from_ptr(ptr: *mut meos_sys::TSequence) -> Self {
                <$seq as $crate::TSequence>::from_inner(ptr)
            }
        }
        impl $crate::call::FromPtr for $seqset {
            type C = meos_sys::TSequenceSet;
            fn from_ptr(ptr: *mut meos_sys::TSequenceSet) -> Self {
                <$seqset as $crate::TSequenceSet>::from_inner(ptr)
            }
        }
    };
}

/// The Rust answer of a MEOS function answering a `C`: the rules of `#take_text`,
/// `#from_meos_timestamp`, `#from_owned_interval` and `#factory`, chosen by the type.
pub(crate) trait Answer<C> {
    /// The answer.
    fn answer(c: C) -> Self;
}

macro_rules! answer_as_itself {
    ($($t:ty),*) => {$(
        impl Answer<$t> for $t {
            fn answer(c: $t) -> $t {
                c
            }
        }
    )*};
}

answer_as_itself!(bool, f32, f64, i8, i16, i32, i64, u8, u16, u32, u64, usize);

impl Answer<()> for () {
    fn answer((): ()) {}
}

/// A predicate MEOS answers as an integer: positive is true.
impl Answer<i32> for bool {
    fn answer(c: i32) -> bool {
        c > 0
    }
}

impl Answer<meos_sys::TimestampTz> for DateTime<Utc> {
    fn answer(c: meos_sys::TimestampTz) -> DateTime<Utc> {
        utils::from_meos_timestamp(c)
    }
}

impl Answer<meos_sys::DateADT> for NaiveDate {
    fn answer(c: meos_sys::DateADT) -> NaiveDate {
        utils::from_meos_date(c)
    }
}

impl Answer<*mut meos_sys::Interval> for TimeDelta {
    fn answer(c: *mut meos_sys::Interval) -> TimeDelta {
        utils::from_owned_interval(c)
    }
}

impl Answer<*mut meos_sys::text> for String {
    fn answer(c: *mut meos_sys::text) -> String {
        utils::take_text(c)
    }
}

impl<T: FromPtr> Answer<*mut T::C> for T {
    fn answer(c: *mut T::C) -> T {
        T::from_ptr(c)
    }
}

/// A value MEOS may not give: `None` for a null pointer.
impl<T: FromPtr> Answer<*mut T::C> for Option<T> {
    fn answer(c: *mut T::C) -> Option<T> {
        (!c.is_null()).then(|| T::from_ptr(c))
    }
}

/// The Rust answer of a MEOS function answering a text or bytes of the size it writes:
/// `#take_meos_string` and `#take_meos_bytes`.
pub(crate) trait AnswerSized<C> {
    /// The answer.
    fn answer_sized(c: C, size: usize) -> Self;
}

impl AnswerSized<*mut c_char> for String {
    fn answer_sized(c: *mut c_char, size: usize) -> String {
        unsafe { utils::take_meos_string(c, size) }.expect("MEOS writes its text as UTF-8")
    }
}

impl AnswerSized<*mut u8> for Vec<u8> {
    fn answer_sized(c: *mut u8, size: usize) -> Vec<u8> {
        unsafe { utils::take_meos_bytes(c, size) }
    }
}

/// The Rust answer of a MEOS function answering an array of the length it writes, each
/// value read as `Answer` reads it, through `#take_meos_array`.
pub(crate) trait AnswerArray<C> {
    /// The answer.
    fn answer_array(c: C, count: i32) -> Self;
}

macro_rules! array_of_itself {
    ($($t:ty),*) => {$(
        impl AnswerArray<*mut $t> for Vec<$t> {
            fn answer_array(c: *mut $t, count: i32) -> Vec<$t> {
                unsafe { utils::take_meos_array(c, count) }
            }
        }
    )*};
}

array_of_itself!(bool, f32, f64, i8, i16, i32, i64, u8, u16, u32, u64);

impl AnswerArray<*mut meos_sys::TimestampTz> for Vec<DateTime<Utc>> {
    fn answer_array(c: *mut meos_sys::TimestampTz, count: i32) -> Self {
        let values = unsafe { utils::take_meos_array(c, count) };
        values.into_iter().map(utils::from_meos_timestamp).collect()
    }
}

impl AnswerArray<*mut meos_sys::DateADT> for Vec<NaiveDate> {
    fn answer_array(c: *mut meos_sys::DateADT, count: i32) -> Self {
        let values = unsafe { utils::take_meos_array(c, count) };
        values.into_iter().map(utils::from_meos_date).collect()
    }
}

impl AnswerArray<*mut *mut meos_sys::text> for Vec<String> {
    fn answer_array(c: *mut *mut meos_sys::text, count: i32) -> Self {
        let values = unsafe { utils::take_meos_array(c, count) };
        values.into_iter().map(utils::take_text).collect()
    }
}

/// The values of an array of pointers, each owned by its value.
impl<T: FromPtr> AnswerArray<*mut *mut T::C> for Vec<T> {
    fn answer_array(c: *mut *mut T::C, count: i32) -> Self {
        let values = unsafe { utils::take_meos_array(c, count) };
        values.into_iter().map(T::from_ptr).collect()
    }
}

/// The pointers of temporal values, the array of `Temporal *` a function reads
/// (`tspatial_stats_make`), as `#Texts` holds those of texts.
pub(crate) struct Temporals(Vec<*const meos_sys::Temporal>);

/// The pointers of the values of a slice, held for the length of the call.
#[allow(dead_code)]
pub(crate) fn temporals(values: &[impl crate::Temporal]) -> Temporals {
    Temporals(values.iter().map(crate::Temporal::inner).collect())
}

impl Arg for Temporals {
    type Held = Temporals;
    fn hold(self) -> Temporals {
        self
    }
}

impl Pass<*mut *mut meos_sys::Temporal> for Temporals {
    fn pass(&self) -> *mut *mut meos_sys::Temporal {
        self.0.as_ptr().cast_mut().cast()
    }
}

/// The pointers of the values of a class, the array of pointers a function reads
/// (`raster_value_series`), as `#Temporals` holds those of temporal values.
pub(crate) struct Pointers<T>(Vec<*const T>);

/// The pointers of the values, held for the length of the call.
pub(crate) fn pointers<T>(values: impl Iterator<Item = *const T>) -> Pointers<T> {
    Pointers(values.collect())
}

impl<T> Arg for Pointers<T> {
    type Held = Pointers<T>;
    fn hold(self) -> Pointers<T> {
        self
    }
}

impl<T> Pass<*mut *const T> for Pointers<T> {
    fn pass(&self) -> *mut *const T {
        self.0.as_ptr().cast_mut()
    }
}

/// A function that states its array without `const` (`geo_collect_garray`) reads it alike.
impl<T> Pass<*mut *mut T> for Pointers<T> {
    fn pass(&self) -> *mut *mut T {
        self.0.as_ptr().cast_mut().cast()
    }
}

/// The values of a class side by side, the array of a C struct a function reads (the spans of
/// `raster_value_series`), each copied for the call.
pub(crate) fn copies<T: Copy>(values: impl Iterator<Item = *const T>) -> Cells<T> {
    // SAFETY: each pointer is that of a value the caller borrows for the call.
    Cells(values.map(|value| unsafe { *value }).collect())
}

/// The values of an array of two dimensions in the order of its rows, the array a function
/// reads with the numbers of rows and columns (`raster_set_values`), held as `#Texts` holds an
/// array of texts. An array without a value is a null pointer, as SQL passes a NULL.
pub(crate) struct Cells<T>(Vec<T>);

/// The values of the rows, `absent` in place of an absent one.
pub(crate) fn block_values<T: Copy>(rows: &[&[Option<T>]], absent: T) -> Cells<T> {
    Cells(rows.iter().flat_map(|row| row.iter().map(|value| value.unwrap_or(absent))).collect())
}

/// Whether each value of the rows is absent.
pub(crate) fn block_absent<T>(rows: &[&[Option<T>]]) -> Cells<bool> {
    Cells(rows.iter().flat_map(|row| row.iter().map(Option::is_none)).collect())
}

/// The number of rows.
pub(crate) fn block_rows<T>(rows: &[&[Option<T>]]) -> usize {
    rows.len()
}

/// The number of columns, that of every row.
///
/// Panics on rows of different lengths, as SQL refuses such an array.
pub(crate) fn block_columns<T>(rows: &[&[Option<T>]]) -> usize {
    let columns = rows.first().map_or(0, |row| row.len());
    assert!(rows.iter().all(|row| row.len() == columns), "the rows of an array have one length");
    columns
}

/// The number of values of the rows.
pub(crate) fn block_count<T>(rows: &[&[Option<T>]]) -> usize {
    rows.iter().map(|row| row.len()).sum()
}

impl<T> Arg for Cells<T> {
    type Held = Cells<T>;
    fn hold(self) -> Cells<T> {
        self
    }
}

impl<T> Pass<*const T> for Cells<T> {
    fn pass(&self) -> *const T {
        if self.0.is_empty() {
            std::ptr::null()
        } else {
            self.0.as_ptr()
        }
    }
}

/// A function that states its array without `const` (`spanset_make`) reads it alike.
impl<T> Pass<*mut T> for Cells<T> {
    fn pass(&self) -> *mut T {
        Pass::<*const T>::pass(self).cast_mut()
    }
}

/// The geometry a row MEOS answers holds, owning a copy, as `#read_block` copies the values of
/// a block: the row is released whole.
pub(crate) fn read_geometry(gs: *const meos_sys::GSERIALIZED) -> crate::Geometry {
    crate::Geometry::from_inner(unsafe { meos_call!(meos_sys::geo_copy(gs)) })
}

/// A class whose values MEOS answers as one block (`spanset_spans`), read by the class's
/// `#from_block`: each value is copied out and the block released.
pub(crate) trait FromBlock: Sized {
    /// The C type of a value.
    type C;
    /// The values of a block of `count` values.
    fn read_block(block: *mut Self::C, count: i32) -> Vec<Self>;
}

/// A scalar MEOS answers in place of a value it doesn't have: the maximum of its type
/// (the distance of two values sharing no time) or a negative number, the guards
/// tools/objectgen.py reads from the catalog (`#SENTINEL_GUARD`). The catalog at the pin
/// states a test of its own (`[no_answer]`) wherever MEOS answers a sentinel, so no member
/// reads this rule there.
#[allow(dead_code)]
pub(crate) trait Sentinel: Copy {
    /// Whether the scalar is the maximum of its type.
    fn is_max(self) -> bool;
    /// Whether the scalar is negative.
    fn is_negative(self) -> bool;
}

macro_rules! sentinel {
    ($($t:ty),*) => {$(
        impl Sentinel for $t {
            fn is_max(self) -> bool {
                self == <$t>::MAX
            }
            fn is_negative(self) -> bool {
                self < <$t>::default()
            }
        }
    )*};
}

sentinel!(f64, f32, i32, i64);

/// Call the MEOS function `f` through `meos_call!` with the arguments the expressions give,
/// each through `Arg` and `Pass`, and read its answer with `Answer`. The forms in brackets
/// read the answers that are more than one C value or that state an absence:
///
/// * `[no_answer]`: `None` where `meos_sys::no_answer::f` says the answer is none;
/// * `[unless_max]`, `[unless_negative]`: `None` for the sentinel MEOS answers;
/// * `[sized size]`: a text or bytes, of the size MEOS writes to `size`;
/// * `[array count]`: an array, of the length MEOS writes to `count`;
/// * `[block count]`: a block of values of a class, of the length MEOS writes to `count`;
/// * `[arrays count first out .. => value]`: the array MEOS answers and those it fills, of
///   the one length it writes to `count`, as the `value` made of them; an array MEOS leaves
///   null is empty; `[blocks count ..]` where the one it answers is a block;
/// * `[flagged count out]`: an array whose elements are `None` where `out` flags them;
/// * `[rows count free(..) row => value]`: an array of a C struct, of the length MEOS writes to
///   `count`, as the `value` made of each `row`; `free` releases the array and what it holds;
/// * `[found out]`: `Some` of the value MEOS writes to `out` where it answers true;
/// * `[read text]`: a reader of the string `text`, answering a `ParseError` for what MEOS
///   can't read, through `#read_text`;
/// * `[read]`: a reader of bytes, through `#read_with`.
macro_rules! meos {
    (@call $f:ident($($a:expr),*)) => {
        meos_sys::$f($($crate::call::Pass::pass(&$crate::call::Arg::hold($a))),*)
    };
    (@made $f:ident($($a:expr),*)) => {
        unsafe { meos_call!(meos!(@call $f($($a),*))) }
    };
    ($f:ident($($a:expr),*)) => {
        $crate::call::Answer::answer(meos!(@made $f($($a),*)))
    };
    ($f:ident($($a:expr),*) [no_answer]) => {{
        let answer = meos!(@made $f($($a),*));
        if meos_sys::no_answer::$f(answer) {
            None
        } else {
            Some($crate::call::Answer::answer(answer))
        }
    }};
    ($f:ident($($a:expr),*) [unless_max]) => {{
        let answer = meos!(@made $f($($a),*));
        if $crate::call::Sentinel::is_max(answer) {
            None
        } else {
            Some($crate::call::Answer::answer(answer))
        }
    }};
    ($f:ident($($a:expr),*) [unless_negative]) => {{
        let answer = meos!(@made $f($($a),*));
        if $crate::call::Sentinel::is_negative(answer) {
            None
        } else {
            Some($crate::call::Answer::answer(answer))
        }
    }};
    ($f:ident($($a:expr),*) [sized $size:ident]) => {{
        let mut $size: usize = 0;
        let answer = meos!(@made $f($($a),*));
        $crate::call::AnswerSized::answer_sized(answer, $size)
    }};
    ($f:ident($($a:expr),*) [array $count:ident]) => {{
        let mut $count: i32 = 0;
        let answer = meos!(@made $f($($a),*));
        $crate::call::AnswerArray::answer_array(answer, $count)
    }};
    ($f:ident($($a:expr),*) [block $count:ident]) => {{
        let mut $count: i32 = 0;
        let answer = meos!(@made $f($($a),*));
        $crate::call::FromBlock::read_block(answer, $count)
    }};
    ($f:ident($($a:expr),*) [arrays $count:ident $first:ident $($out:ident)* => $value:expr]) => {{
        let mut $count: i32 = 0;
        $(let mut $out = std::ptr::null_mut();)*
        let $first = meos!(@made $f($($a),*));
        let $first = $crate::call::AnswerArray::answer_array($first, $count);
        $(let $out = $crate::call::AnswerArray::answer_array($out, $count);)*
        $value
    }};
    ($f:ident($($a:expr),*) [blocks $count:ident $first:ident $($out:ident)* => $value:expr]) => {{
        let mut $count: i32 = 0;
        $(let mut $out = std::ptr::null_mut();)*
        let $first = meos!(@made $f($($a),*));
        let $first = $crate::call::FromBlock::read_block($first, $count);
        $(let $out = $crate::call::AnswerArray::answer_array($out, $count);)*
        $value
    }};
    ($f:ident($($a:expr),*) [rows $count:ident $free:ident($($n:ident)?) $row:ident => $value:expr]) => {{
        let mut $count: i32 = 0;
        let rows = meos!(@made $f($($a),*));
        let answer = (0..usize::try_from($count).unwrap_or(0))
            .map(|i| {
                // SAFETY: MEOS answers `count` rows, released once all are read.
                let $row = unsafe { &*rows.add(i) };
                $value
            })
            .collect();
        if !rows.is_null() {
            // SAFETY: the rows are MEOS's own allocation, and no value read from them borrows it.
            unsafe { meos_sys::$free(rows.cast() $(, $n)?) };
        }
        answer
    }};
    ($f:ident($($a:expr),*) [flagged $count:ident $out:ident]) => {{
        let mut $count: i32 = 0;
        let mut $out = std::ptr::null_mut();
        let answer = meos!(@made $f($($a),*));
        let values: Vec<_> = $crate::call::AnswerArray::answer_array(answer, $count);
        let absent: Vec<bool> = $crate::call::AnswerArray::answer_array($out, $count);
        let mut absent = absent.into_iter();
        values.into_iter().map(|value| (!absent.next().unwrap_or(false)).then_some(value)).collect()
    }};
    ($f:ident($($a:expr),*) [found $out:ident]) => {{
        // SAFETY: MEOS writes the value before answering true; a zero value is never read.
        let mut $out = unsafe { std::mem::zeroed() };
        let found: bool = meos!(@made $f($($a),*));
        found.then(|| $crate::call::Answer::answer($out))
    }};
    ($f:ident($($a:expr),*) [read $text:ident]) => {
        $crate::read_text($text, |$text| unsafe { meos!(@call $f($($a),*)) })
            .map(|answer| $crate::call::Answer::answer(answer))
    };
    ($f:ident($($a:expr),*) [read]) => {
        $crate::read_with(|| unsafe { meos!(@call $f($($a),*)) })
            .map(|answer| $crate::call::Answer::answer(answer))
    };
}

/// The methods of a class, one line each: its attributes and documentation, its Rust
/// signature, then `=` and the MEOS call `meos!` makes, with the form in brackets that
/// reads its answer.
///
/// ```text
/// methods! {
///     /// Return a float span shifted and/or scaled by two values.
///     #[doc(alias = "floatspan_shift_scale")]
///     fn shift_scale(&self, shift: f64, width: f64, hasshift: bool, haswidth: bool) -> FloatSpan
///         = floatspan_shift_scale(self.inner(), shift, width, hasshift, haswidth);
/// }
/// ```
macro_rules! methods {
    ($($(#[$attr:meta])* fn $name:ident($($param:tt)*) -> $ret:ty
        = $f:ident($($a:expr),* $(,)?) $([$($form:tt)*])?;)*) => {$(
        $(#[$attr])*
        pub fn $name($($param)*) -> $ret {
            meos!($f($($a),*) $([$($form)*])?)
        }
    )*};
}
