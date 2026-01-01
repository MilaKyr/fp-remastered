use time::PrimitiveDateTime;

pub(crate) fn get_time() -> PrimitiveDateTime {
    let now_odt = time::OffsetDateTime::now_utc();
    PrimitiveDateTime::new(now_odt.date(), now_odt.time())
}