use derive_enum_from::EnumFrom;

#[derive(Debug, PartialEq, Eq, EnumFrom)]
pub enum MyEnumUnit {
    ValueU32(#[from] u32),
    ValueU64(#[from] u64),
}

#[derive(Debug, PartialEq, Eq, EnumFrom)]
pub enum MyEnumNamed {
    ValueU32{
        #[from]
        value: u32,
    },
    ValueU64 {
        #[from]
        value: u64,
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_construct_unit_32() {
        let value: MyEnumUnit = 100u32.into();
        assert_eq!(MyEnumUnit::ValueU32(100u32), value);
    }

    #[test]
    fn test_construct_unit_64() {
        let value: MyEnumUnit = 100u64.into();
        assert_eq!(MyEnumUnit::ValueU64(100u64), value);
    }

    #[test]
    fn test_construct_named_32() {
        let value: MyEnumNamed = 100u32.into();
        assert_eq!(MyEnumNamed::ValueU32 { value: 100u32 }, value);
    }

    #[test]
    fn test_construct_named_64() {
        let value: MyEnumNamed = 100u64.into();
        assert_eq!(MyEnumNamed::ValueU64 { value: 100u64 }, value);
    }

}
