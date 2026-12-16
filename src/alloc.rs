use core::alloc::{GlobalAlloc};

#[macro_export]
macro_rules! allocator {
    ($name: ident, $arena_size: ty) => {
      struct $name {
        arena: [u8; $arena_size]
      }
    };
}
