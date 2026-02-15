use derive_enum_from::EnumFrom;

#[derive(Debug, PartialEq, Eq, EnumFrom)]
pub enum MyEnumUnit<T> {
    ValueU32(#[from] u32),
    ValueOther(T),
}

#[derive(Debug, PartialEq, Eq, EnumFrom)]
pub enum MyEnumNamed<T> {
    ValueU32{
        #[from]
        value: u32,
    },
    ValueOther {
        value: T,
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_construct_unit_32() {
        let value: MyEnumUnit<u64> = 100u32.into();
        assert_eq!(MyEnumUnit::ValueU32(100u32), value);
    }

    #[test]
    fn test_construct_named_32() {
        let value: MyEnumNamed<u64> = 100u32.into();
        assert_eq!(MyEnumNamed::ValueU32 { value: 100u32 }, value);
    }

}

