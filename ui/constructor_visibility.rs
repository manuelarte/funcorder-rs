#![allow(unused)]

struct PrivateFirst;

impl PrivateFirst {
    fn private_new() -> Self {
        Self
    }

    pub fn new() -> Self {
        //~^ funcorder_rs
        Self
    }
}

struct CrateFirst;

impl CrateFirst {
    pub(crate) fn crate_new() -> Option<Self> {
        Some(Self)
    }

    pub fn new() -> Option<Self> {
        //~^ funcorder_rs
        Some(Self)
    }
}

mod scoped {
    struct SuperFirst;

    impl SuperFirst {
        pub(super) fn super_new() -> Result<Self, ()> {
            Ok(Self)
        }

        pub fn new() -> Result<Self, ()> {
            //~^ funcorder_rs
            Ok(Self)
        }
    }

    struct ScopedFirst;

    impl ScopedFirst {
        pub(in crate::scoped) fn scoped_new() -> ScopedFirst {
            ScopedFirst
        }

        pub fn new() -> ScopedFirst {
            //~^ funcorder_rs
            ScopedFirst
        }
    }

    struct Ordered;

    // No ordering is required within a visibility category.
    impl Ordered {
        pub fn new() -> Self {
            Self
        }

        pub fn maybe_new() -> Option<Self> {
            Some(Self)
        }

        fn private_new() -> Self {
            Self
        }

        pub(crate) fn crate_new() -> Option<Self> {
            Some(Self)
        }

        pub(super) fn super_new() -> Result<Self, ()> {
            Ok(Self)
        }

        pub(in crate::scoped) fn scoped_new() -> Self {
            Self
        }

        pub fn public_method(&self) {}

        // Returning Self with a receiver does not make this a constructor.
        pub fn duplicate(&self) -> Self {
            Self
        }

        fn private_method(&self) {}
    }
}

struct PublicMethodFirst;

impl PublicMethodFirst {
    pub fn public_method(&self) {}

    fn private_new() -> Option<Self> {
        //~^ funcorder_rs
        Some(Self)
    }
}

struct PrivateMethodFirst;

impl PrivateMethodFirst {
    fn private_method(&self) {}

    pub(crate) fn crate_new() -> Result<Self, ()> {
        //~^ funcorder_rs
        Ok(Self)
    }
}

fn main() {}
