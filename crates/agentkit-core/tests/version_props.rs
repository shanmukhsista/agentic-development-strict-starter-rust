//! Property tests for the `Version` value type.

// Reason: integration-test plumbing uses proptest which can panic internally; the
// workspace policy denies panic/unwrap/expect but tests must read naturally.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use agentkit_core::Version;
use proptest::prelude::*;

fn any_version() -> impl Strategy<Value = Version> {
    (0u32..1024, 0u32..1024, 0u32..1024).prop_map(|(major, minor, patch)| Version {
        major,
        minor,
        patch,
    })
}

proptest! {
    #[test]
    fn equality_is_reflexive(v in any_version()) {
        prop_assert_eq!(v, v);
    }

    #[test]
    fn ordering_is_total(a in any_version(), b in any_version()) {
        let lt = a < b;
        let eq = a == b;
        let gt = a > b;
        prop_assert_eq!(usize::from(lt) + usize::from(eq) + usize::from(gt), 1);
    }
}
