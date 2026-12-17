use lsp_types::request::Completion;

use crate::{
    completions::completion_fixture,
    support::insta::{test_transform_plain, test_transform_with_macros},
};

#[test]
fn self_completions_trait() {
    test_transform_plain!(Completion, completion_fixture(), "
    trait Foo {
        fn bar() {
            Self::<caret>
        }
    }
    ",@r#"
    caret = """
            Self::<caret>
    """

    [[completions]]
    completion_label = "bar(...)"
    completion_label_type_info = "fn() -> ()"
    insert_text = "bar()"
    "#);
}

#[test]
fn self_completions_impl() {
    test_transform_plain!(Completion, completion_fixture(), "
    trait AbMaker<T> {
        fn a() -> T;
        fn b(c: T) -> T;
    }

    impl AbMakerFelt252 of AbMaker<felt252> {
        fn a() -> felt252 {
            Self::<caret>
        }
    }
    ",@r#"
    caret = """
            Self::<caret>
    """

    [[completions]]
    completion_label = "a(...)"
    completion_label_type_info = "fn() -> T"
    insert_text = "a()"

    [[completions]]
    completion_label = "b(...)"
    completion_label_type_info = "fn(c: T) -> T"
    insert_text = "b(${1:c})"
    "#);
}

#[test]
fn self_completions_macro() {
    test_transform_with_macros!(Completion, completion_fixture(), "
    #[complex_attribute_macro_v2]
    trait Foo {
        fn bar() {
            Self::<caret>
        }
    }
    ",@r#"
    caret = """
            Self::<caret>
    """

    [[completions]]
    completion_label = "bar(...)"
    completion_label_type_info = "fn() -> ()"
    insert_text = "bar()"
    "#);
}

#[test]
fn type_bound() {
    test_transform_plain!(Completion, completion_fixture(), r#"
    fn foo<T, +D<caret>>() {}
    "#, @r#"
    caret = """
    fn foo<T, +D<caret>>() {}
    """

    [[completions]]
    completion_label = "Default"

    [[completions]]
    completion_label = "Deref"

    [[completions]]
    completion_label = "Destruct"

    [[completions]]
    completion_label = "Div"

    [[completions]]
    completion_label = "DivRem"

    [[completions]]
    completion_label = "Drop"

    [[completions]]
    completion_label = "Debug"
    completion_label_path = "(use core::fmt::Debug)"
    text_edits = ["""
    use core::fmt::Debug;

    """]

    [[completions]]
    completion_label = "DerefMut"
    completion_label_path = "(use core::ops::DerefMut)"
    text_edits = ["""
    use core::ops::DerefMut;

    """]

    [[completions]]
    completion_label = "Display"
    completion_label_path = "(use core::fmt::Display)"
    text_edits = ["""
    use core::fmt::Display;

    """]

    [[completions]]
    completion_label = "DivAssign"
    completion_label_path = "(use core::ops::DivAssign)"
    text_edits = ["""
    use core::ops::DivAssign;

    """]

    [[completions]]
    completion_label = "DivEq"
    completion_label_path = "(use core::traits::DivEq)"
    text_edits = ["""
    use core::traits::DivEq;

    """]

    [[completions]]
    completion_label = "DivRem"
    completion_label_path = "(use core::num::traits::DivRem)"
    text_edits = ["""
    use core::num::traits::DivRem;

    """]

    [[completions]]
    completion_label = "DivRemHelper"
    completion_label_path = "(use core::internal::bounded_int::DivRemHelper)"
    text_edits = ["""
    use core::internal::bounded_int::DivRemHelper;

    """]
    "#);
}

#[test]
fn negative_type_bound() {
    test_transform_plain!(Completion, completion_fixture(), r#"
    trait Trait<T> {}
    impl Impl<T, -D<caret>> of Trait<T> {}
    "#, @r#"
    caret = """
    impl Impl<T, -D<caret>> of Trait<T> {}
    """

    [[completions]]
    completion_label = "Default"

    [[completions]]
    completion_label = "Deref"

    [[completions]]
    completion_label = "Destruct"

    [[completions]]
    completion_label = "Div"

    [[completions]]
    completion_label = "DivRem"

    [[completions]]
    completion_label = "Drop"

    [[completions]]
    completion_label = "Debug"
    completion_label_path = "(use core::fmt::Debug)"
    text_edits = ["""
    use core::fmt::Debug;

    """]

    [[completions]]
    completion_label = "DerefMut"
    completion_label_path = "(use core::ops::DerefMut)"
    text_edits = ["""
    use core::ops::DerefMut;

    """]

    [[completions]]
    completion_label = "Display"
    completion_label_path = "(use core::fmt::Display)"
    text_edits = ["""
    use core::fmt::Display;

    """]

    [[completions]]
    completion_label = "DivAssign"
    completion_label_path = "(use core::ops::DivAssign)"
    text_edits = ["""
    use core::ops::DivAssign;

    """]

    [[completions]]
    completion_label = "DivEq"
    completion_label_path = "(use core::traits::DivEq)"
    text_edits = ["""
    use core::traits::DivEq;

    """]

    [[completions]]
    completion_label = "DivRem"
    completion_label_path = "(use core::num::traits::DivRem)"
    text_edits = ["""
    use core::num::traits::DivRem;

    """]

    [[completions]]
    completion_label = "DivRemHelper"
    completion_label_path = "(use core::internal::bounded_int::DivRemHelper)"
    text_edits = ["""
    use core::internal::bounded_int::DivRemHelper;

    """]
    "#);
}

#[test]
fn impl_bound() {
    test_transform_plain!(Completion, completion_fixture(), r#"
    fn foo<T, +D<caret>>() {}
    "#, @r#"
    caret = """
    fn foo<T, +D<caret>>() {}
    """

    [[completions]]
    completion_label = "Default"

    [[completions]]
    completion_label = "Deref"

    [[completions]]
    completion_label = "Destruct"

    [[completions]]
    completion_label = "Div"

    [[completions]]
    completion_label = "DivRem"

    [[completions]]
    completion_label = "Drop"

    [[completions]]
    completion_label = "Debug"
    completion_label_path = "(use core::fmt::Debug)"
    text_edits = ["""
    use core::fmt::Debug;

    """]

    [[completions]]
    completion_label = "DerefMut"
    completion_label_path = "(use core::ops::DerefMut)"
    text_edits = ["""
    use core::ops::DerefMut;

    """]

    [[completions]]
    completion_label = "Display"
    completion_label_path = "(use core::fmt::Display)"
    text_edits = ["""
    use core::fmt::Display;

    """]

    [[completions]]
    completion_label = "DivAssign"
    completion_label_path = "(use core::ops::DivAssign)"
    text_edits = ["""
    use core::ops::DivAssign;

    """]

    [[completions]]
    completion_label = "DivEq"
    completion_label_path = "(use core::traits::DivEq)"
    text_edits = ["""
    use core::traits::DivEq;

    """]

    [[completions]]
    completion_label = "DivRem"
    completion_label_path = "(use core::num::traits::DivRem)"
    text_edits = ["""
    use core::num::traits::DivRem;

    """]

    [[completions]]
    completion_label = "DivRemHelper"
    completion_label_path = "(use core::internal::bounded_int::DivRemHelper)"
    text_edits = ["""
    use core::internal::bounded_int::DivRemHelper;

    """]
    "#);
}

#[test]
fn named_impl_bound() {
    test_transform_plain!(Completion, completion_fixture(), r#"
    fn foo<T, impl I: D<caret>>() {}
    "#, @r#"
    caret = """
    fn foo<T, impl I: D<caret>>() {}
    """

    [[completions]]
    completion_label = "Default"

    [[completions]]
    completion_label = "Deref"

    [[completions]]
    completion_label = "Destruct"

    [[completions]]
    completion_label = "Div"

    [[completions]]
    completion_label = "DivRem"

    [[completions]]
    completion_label = "Drop"

    [[completions]]
    completion_label = "Debug"
    completion_label_path = "(use core::fmt::Debug)"
    text_edits = ["""
    use core::fmt::Debug;

    """]

    [[completions]]
    completion_label = "DerefMut"
    completion_label_path = "(use core::ops::DerefMut)"
    text_edits = ["""
    use core::ops::DerefMut;

    """]

    [[completions]]
    completion_label = "Display"
    completion_label_path = "(use core::fmt::Display)"
    text_edits = ["""
    use core::fmt::Display;

    """]

    [[completions]]
    completion_label = "DivAssign"
    completion_label_path = "(use core::ops::DivAssign)"
    text_edits = ["""
    use core::ops::DivAssign;

    """]

    [[completions]]
    completion_label = "DivEq"
    completion_label_path = "(use core::traits::DivEq)"
    text_edits = ["""
    use core::traits::DivEq;

    """]

    [[completions]]
    completion_label = "DivRem"
    completion_label_path = "(use core::num::traits::DivRem)"
    text_edits = ["""
    use core::num::traits::DivRem;

    """]

    [[completions]]
    completion_label = "DivRemHelper"
    completion_label_path = "(use core::internal::bounded_int::DivRemHelper)"
    text_edits = ["""
    use core::internal::bounded_int::DivRemHelper;

    """]
    "#);
}

#[test]
fn type_bound_generic_arg() {
    test_transform_plain!(Completion, completion_fixture(), r#"
    fn foo<T, +Drop<Fel<caret>>>() {}
    "#, @r#"
    caret = """
    fn foo<T, +Drop<Fel<caret>>>() {}
    """

    [[completions]]
    completion_label = "Felt252DictTrait"

    [[completions]]
    completion_label = "Felt252DictValue"

    [[completions]]
    completion_label = "False"
    completion_label_path = "(use bool::False)"
    text_edits = ["""
    use bool::False;

    """]

    [[completions]]
    completion_label = "Felt252Dict"
    completion_label_path = "(use core::dict::Felt252Dict)"
    text_edits = ["""
    use core::dict::Felt252Dict;

    """]

    [[completions]]
    completion_label = "Felt252DictEntry"
    completion_label_path = "(use core::dict::Felt252DictEntry)"
    text_edits = ["""
    use core::dict::Felt252DictEntry;

    """]

    [[completions]]
    completion_label = "Felt252DictEntryTrait"
    completion_label_path = "(use core::dict::Felt252DictEntryTrait)"
    text_edits = ["""
    use core::dict::Felt252DictEntryTrait;

    """]

    [[completions]]
    completion_label = "Felt252TryIntoClassHash"
    completion_label_path = "(use starknet::class_hash::Felt252TryIntoClassHash)"
    text_edits = ["""
    use starknet::class_hash::Felt252TryIntoClassHash;

    """]

    [[completions]]
    completion_label = "Felt252TryIntoContractAddress"
    completion_label_path = "(use starknet::contract_address::Felt252TryIntoContractAddress)"
    text_edits = ["""
    use starknet::contract_address::Felt252TryIntoContractAddress;

    """]

    [[completions]]
    completion_label = "Felt252TryIntoEthAddress"
    completion_label_path = "(use starknet::eth_address::Felt252TryIntoEthAddress)"
    text_edits = ["""
    use starknet::eth_address::Felt252TryIntoEthAddress;

    """]
    "#);
}

#[test]
fn type_bound_user_trait() {
    test_transform_plain!(Completion, completion_fixture(), r#"
    trait Traicik<T> {}
    fn foo<T, +Trai<caret>>() {}
    "#, @r#"
    caret = """
    fn foo<T, +Trai<caret>>() {}
    """

    [[completions]]
    completion_label = "Traicik"

    [[completions]]
    completion_label = "BoxTrait"

    [[completions]]
    completion_label = "TrimMaxHelper"
    completion_label_path = "(use core::internal::bounded_int::TrimMaxHelper)"
    text_edits = ["""
    use core::internal::bounded_int::TrimMaxHelper;

    """]

    [[completions]]
    completion_label = "TrimMinHelper"
    completion_label_path = "(use core::internal::bounded_int::TrimMinHelper)"
    text_edits = ["""
    use core::internal::bounded_int::TrimMinHelper;

    """]

    [[completions]]
    completion_label = "VecTrait"
    completion_label_path = "(use starknet::storage::VecTrait)"
    text_edits = ["""
    use starknet::storage::VecTrait;

    """]

    [[completions]]
    completion_label = "traits"
    completion_label_path = "(use core::num::traits)"
    text_edits = ["""
    use core::num::traits;

    """]

    [[completions]]
    completion_label = "traits"
    completion_label_path = "(use core::traits)"
    text_edits = ["""
    use core::traits;

    """]

    [[completions]]
    completion_label = "wrapping"
    completion_label_path = "(use core::num::traits::ops::wrapping)"
    text_edits = ["""
    use core::num::traits::ops::wrapping;

    """]
    "#);
}

#[test]
fn self_completions_partially_typed() {
    test_transform_plain!(Completion, completion_fixture(), "
    trait AbMaker<T> {
        fn alpha() -> T;
        fn beta(c: T) -> T;
    }
    impl AbMakerFelt252 of AbMaker<felt252> {
        fn alpha() -> felt252 {
            Self::be<caret>
        }
    }
    ",@r#"
    caret = """
            Self::be<caret>
    """

    [[completions]]
    completion_label = "beta(...)"
    completion_label_type_info = "fn(c: T) -> T"
    insert_text = "beta(${1:c})"
    "#);
}

#[test]
fn self_completions_function_with_typo() {
    test_transform_plain!(Completion, completion_fixture(), "
    trait AbMaker<T> {
        fn bar() -> T;
        fn foo(c: T) -> T;
    }
    impl AbMakerFelt252 of AbMaker<felt252> {
        fn foo(c: felt252) -> felt252 {
            Self::bxr<caret>
        }
    }
    ",@r#"
    caret = """
            Self::bxr<caret>
    """

    [[completions]]
    completion_label = "bar(...)"
    completion_label_type_info = "fn() -> T"
    insert_text = "bar()"
    "#);
}

#[test]
fn trait_path_function_with_typo() {
    test_transform_plain!(Completion, completion_fixture(), "
    trait AbMaker {
        fn bar() -> felt252;
        fn foo(c: felt252) -> felt252;
    }
    fn f() {
        AbMaker::bxr<caret>
    }
    ",@r#"
    caret = """
        AbMaker::bxr<caret>
    """

    [[completions]]
    completion_label = "bar(...)"
    completion_label_type_info = "fn() -> felt252"
    insert_text = "bar()"
    "#);
}
