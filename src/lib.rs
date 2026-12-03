#![no_std]
#![doc = include_str!("../README.md")]

extern crate self as reportable;

/// Derive [`Reportable`] using an explicit annotation on each enum variant.
///
/// See the [crate documentation](crate) for supported annotations.
pub use reportable_derive::Reportable;

/// Who should receive an error's diagnostic details.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "diesel",
    derive(diesel::expression::AsExpression, diesel::deserialize::FromSqlRow)
)]
#[cfg_attr(feature = "diesel", diesel(sql_type = diesel::sql_types::Text))]
pub enum ReportTo {
    /// An internal failure for operators to investigate.
    ///
    /// The caller can still receive a generic failure response.
    Internal,
    /// An expected failure for the caller to handle.
    Caller,
}

/// Classifies an error without logging it or choosing a transport or retry policy.
///
/// This trait does not require [`core::error::Error`]. It can be implemented
/// manually when classification depends on a value rather than a variant.
pub trait Reportable {
    /// Return the intended recipient of the error's diagnostic details.
    fn report_to(&self) -> ReportTo;
}

impl<T: Reportable + ?Sized> Reportable for &T {
    fn report_to(&self) -> ReportTo {
        T::report_to(self)
    }
}

#[cfg(feature = "diesel")]
mod diesel_impls {
    extern crate alloc;

    use super::ReportTo;
    use alloc::{format, string::String};
    use diesel::{
        backend::Backend,
        deserialize::{self, FromSql},
        serialize::{self, Output, ToSql},
        sql_types::Text,
    };

    // Stored as lowercase text so any backend's text column can hold it and
    // the values match the `#[reportable(...)]` annotation names.
    impl ReportTo {
        const fn as_db_str(self) -> &'static str {
            match self {
                Self::Internal => "internal",
                Self::Caller => "caller",
            }
        }
    }

    impl<DB> ToSql<Text, DB> for ReportTo
    where
        DB: Backend,
        str: ToSql<Text, DB>,
    {
        fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, DB>) -> serialize::Result {
            self.as_db_str().to_sql(out)
        }
    }

    impl<DB> FromSql<Text, DB> for ReportTo
    where
        DB: Backend,
        String: FromSql<Text, DB>,
    {
        fn from_sql(bytes: DB::RawValue<'_>) -> deserialize::Result<Self> {
            match String::from_sql(bytes)?.as_str() {
                "internal" => Ok(Self::Internal),
                "caller" => Ok(Self::Caller),
                other => Err(format!("unrecognized ReportTo value: {other:?}").into()),
            }
        }
    }
}
