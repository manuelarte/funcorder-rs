struct C;

// Option<Self> should be considered a constructor
impl C {
    pub fn foo(&self) {}

    pub fn maybe_new() -> Option<Self> {
        Option::Some(C)
    }
}

struct E;

// Using Result<E>, should still be considered a constructor
impl E {
    pub fn foo(&self) {}

    pub fn try_new() -> Result<E, ()> {
        Ok(E {})
    }
}

fn main() {}
