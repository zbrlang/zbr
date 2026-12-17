use std::num::NonZeroU64;

pub fn new<T: From<NonZeroU64>>(raw: u64) -> T {
    T::from(NonZeroU64::new(raw).unwrap_or(NonZeroU64::MIN))
}
