//! A malformed input function must be REPORTED, not panicked on.
//!
//! `allocate_registers` used to `.expect("use before def")` while building live ranges. A client
//! that cannot afford to run `debug_utils::validate_function` on every function — or that builds
//! with `panic = "abort"`, where one bad function takes down the whole process instead of one
//! compilation — had no way to survive that. It is now
//! `RegAllocError::MalformedFunction`.

use regalloc3::debug_utils::{GenericFunction, GenericRegInfo};
use regalloc3::{Options, RegAllocError, RegisterAllocator};

/// `%0` is USED by inst0 and never defined anywhere — the exact shape that used to panic.
const USE_BEFORE_DEF: &str = "\
%0 = bank0
block0 freq(1.0) entry_point:
    inst Use(%0):class0
    ret
";

#[test]
fn use_before_def_is_an_error_not_a_panic() {
    let reginfo = GenericRegInfo::parse(include_str!("../example_reginfo/aarch64.reginfo"))
        .expect("reginfo parses");
    let func = GenericFunction::parse(USE_BEFORE_DEF).expect("function parses");

    // The validator catches it too — that is not in question, and it is what a client SHOULD run.
    assert!(
        regalloc3::debug_utils::validate_function(&func, &reginfo).is_err(),
        "the validator should reject a use with no def"
    );

    // The point of this test: the allocator itself returns rather than unwinding.
    let mut ra = RegisterAllocator::new();
    match ra.allocate_registers(&func, &reginfo, &Options::default()) {
        Err(RegAllocError::MalformedFunction(what)) => {
            assert!(what.contains("use before def"), "unexpected reason: {what}");
        }
        Err(other) => panic!("wrong error: {other:?}"),
        Ok(_) => panic!("a use with no def must not allocate successfully"),
    }
}
