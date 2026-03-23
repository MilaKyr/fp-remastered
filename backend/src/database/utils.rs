use time::PrimitiveDateTime;

/// Build Primitive datetime from current OffsetDateTime
pub(crate) fn get_time_from(now: time::OffsetDateTime) -> PrimitiveDateTime {
    PrimitiveDateTime::new(now.date(), now.time())
}

/// Returns current datitime
pub(crate) fn get_time() -> PrimitiveDateTime {
    let now_odt = time::OffsetDateTime::now_utc();
    get_time_from(now_odt)
}
