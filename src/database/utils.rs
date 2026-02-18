use time::PrimitiveDateTime;

pub(crate) fn get_time_from(now: time::OffsetDateTime) -> PrimitiveDateTime {
    PrimitiveDateTime::new(now.date(), now.time())
}

pub(crate) fn get_time() -> PrimitiveDateTime {
    let now_odt = time::OffsetDateTime::now_utc();
    get_time_from(now_odt)
}
