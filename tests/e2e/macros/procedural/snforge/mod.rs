use indoc::indoc;

use crate::macros::{
    fixtures::{
        ProjectWithSnforgeIntegrationTest, ProjectWithSnforgeUnitTest,
        ProjectWithSnforgeUnitTestAndUserDefinedInlineMacros,
    },
    test_macro_expansion_and_diagnostics,
};

#[test]
fn unit_test_simple() {
    test_macro_expansion_and_diagnostics!(
        project = ProjectWithSnforgeUnitTest,
        cwd = "test_package",
        files {
            "test_package/src/lib.cairo" => indoc!(r#"
                #[cfg(test)]
                mod tests {
                    #[test]<caret>
                    fn test_nothing() {
                        <caret>assert(1 == 1, 'Who knows');
                    }
                }
            "#)
        }
    );
}

#[test]
fn unit_test_with_assert_macro() {
    test_macro_expansion_and_diagnostics!(
        project = ProjectWithSnforgeUnitTest,
        cwd = "test_package",
        files {
            "test_package/src/lib.cairo" => indoc!(r#"
                #[cfg(test)]
                mod tests {
                    #[test]<caret>
                    fn test_nothing() {
                        <caret>assert_eq!(1, 1, "Who knows");
                    }
                }
            "#)
        }
    );
}

#[test]
fn unit_test_with_fuzzer() {
    test_macro_expansion_and_diagnostics!(
        project = ProjectWithSnforgeIntegrationTest,
        cwd = "test_package",
        files {
            "test_package/tests/test.cairo" => indoc!(r#"
                #[test]<caret>
                #[fuzzer]
                fn a(_a: felt252) {
                    let mut hehe = _a;
                    hehe += 10 + 5;
                    hehe -= 7;
                }
            "#)
        }
    );
}

#[test]
fn integration_test_with_fork_and_fuzzer() {
    test_macro_expansion_and_diagnostics!(
        project = ProjectWithSnforgeIntegrationTest,
        cwd = "test_package",
        files {
            "test_package/tests/test.cairo" => indoc!(r#"
                #[test]<caret>
                #[fork(<caret>"SEPOLIA_LATEST")]
                #[fuzzer(runs: 100,<caret> seed: 0x1234)]
                fn test_nothing(x: felt252) {
                    <caret>assert(x == x, 'Who knows');
                }
            "#)
        }
    );
}

#[test]
fn unit_test_after_top_level_macro_call() {
    test_macro_expansion_and_diagnostics!(
        project = ProjectWithSnforgeUnitTestAndUserDefinedInlineMacros,
        cwd = "test_package",
        files {
            "test_package/src/lib.cairo" => indoc!(r#"
                pub macro inc {
                    ($x:expr) => { $x + 1 };
                }

                crate::inc!(2);

                #[test]<caret>
                fn test() {
                    inc!(0);
                }
            "#)
        }
    );
}

#[test]
fn unit_test_before_top_level_macro_call() {
    test_macro_expansion_and_diagnostics!(
        project = ProjectWithSnforgeUnitTestAndUserDefinedInlineMacros,
        cwd = "test_package",
        files {
            "test_package/src/lib.cairo" => indoc!(r#"
                pub macro inc {
                    ($x:expr) => { $x + 1 };
                }

                #[test]<caret>
                fn test() {
                    inc!(0);
                }

                crate::inc!(2);
            "#)
        }
    );
}
