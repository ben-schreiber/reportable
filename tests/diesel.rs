#![cfg(feature = "diesel")]

use diesel::{connection::SimpleConnection, prelude::*, sql_types::Text};
use reportable::ReportTo;

diesel::table! {
    errors (id) {
        id -> Integer,
        report_to -> Text,
    }
}

fn connection() -> SqliteConnection {
    let mut conn = SqliteConnection::establish(":memory:").unwrap();
    conn.batch_execute("CREATE TABLE errors (id INTEGER PRIMARY KEY, report_to TEXT NOT NULL)")
        .unwrap();
    conn
}

#[test]
fn round_trips_through_text_column() {
    let mut conn = connection();
    diesel::insert_into(errors::table)
        .values([
            (errors::id.eq(1), errors::report_to.eq(ReportTo::Internal)),
            (errors::id.eq(2), errors::report_to.eq(ReportTo::Caller)),
        ])
        .execute(&mut conn)
        .unwrap();

    let callers: Vec<(i32, ReportTo)> = errors::table
        .filter(errors::report_to.eq(ReportTo::Caller))
        .load(&mut conn)
        .unwrap();
    assert_eq!(callers, [(2, ReportTo::Caller)]);

    let raw: Vec<String> = errors::table
        .select(errors::report_to)
        .order(errors::id)
        .load(&mut conn)
        .unwrap();
    assert_eq!(raw, ["internal", "caller"]);

    let nullable: Option<ReportTo> =
        diesel::select(Some(ReportTo::Caller).into_sql::<diesel::sql_types::Nullable<Text>>())
            .get_result(&mut conn)
            .unwrap();
    assert_eq!(nullable, Some(ReportTo::Caller));
}

#[test]
fn rejects_unknown_text() {
    let mut conn = connection();
    conn.batch_execute("INSERT INTO errors VALUES (1, 'other')")
        .unwrap();
    let result = errors::table
        .select(errors::report_to)
        .first::<ReportTo>(&mut conn);
    assert!(matches!(
        result,
        Err(diesel::result::Error::DeserializationError(_))
    ));
}
