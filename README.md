# derive-enum-from

Provides a procedural macro to quickly generate `From` implementations for a given enum.

Example usage:

```rust
use derive_enum_from::EnumFrom;

#[derive(Debug, PartialEq, EnumFrom)]
pub enum Number {
    I32(#[from] i32),
    I64(#[from] i64),
    // ...
}

// Now, Number implements From<i32> and From<i64>

let value1: Number = 100i32.into();
let value2: Number = Number::I32(100i32);
assert_eq!(value1, value2);

let value1: Number = 100i64.into();
let value2: Number = Number::I64(100i64);
assert_eq!(value1, value2);
```


## Similar work

The syntax of this macro was inspired by [thiserror](https://docs.rs/thiserror/latest/thiserror/) which provides a similar `#[from]` attribute.
