# funcorder-rs

[![CI](https://github.com/manuelarte/funcorder-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/manuelarte/funcorder-rs/actions/workflows/ci.yml)

A linter based on the Go Uber style guideline [Function Grouping And Ordering][uber-function].

## What it does

Checks non-macro-expanded functions in inherent `impl` blocks, ordering
public constructor-like associated functions first, then restricted-visibility
constructors, then public receiver methods, then restricted-visibility receiver
methods. Constructors can return the implementing type directly, `Option<Self>`,
or `Result<Self, _>`. Only `pub` constructors are public; private constructors and
those with `pub(crate)`, `pub(super)`, or `pub(in ...)` visibility are restricted.

## Why is this bad?

Following a consistent order for methods within an `impl` block improves readability
and maintainability. Constructors are often the entry point for creating instances
of a struct, so placing them first makes the API clearer. A logical grouping
of methods by visibility further enhances code comprehension.

## Example

```rust
struct MyStruct;

impl MyStruct {
    fn private_method(&self) {} // Bad: restricted method before constructor

    pub fn constructor() -> Self {
        MyStruct
    }

    pub(crate) fn crate_method(&self) {}

    pub fn public_method(&self) {}
}
```

Use instead:

```rust
struct MyStruct;

impl MyStruct {
    pub fn constructor() -> Self {
        MyStruct
    }

    fn private_constructor() -> Self {
        MyStruct
    }

    pub fn public_method(&self) {}

    pub(crate) fn crate_method(&self) {}

    fn private_method(&self) {}
}
```

## How to use it

**funcorder-rs** is using [dylint][dylint]. Check in their GitHub page how to use it.

For reference:

```toml
[workspace.metadata.dylint]
libraries = [
    { git = "https://github.com/manuelarte/funcorder-rs" },
]
```

[dylint]: https://github.com/trailofbits/dylint/
[uber-function]: https://github.com/uber-go/guide/blob/master/style.md#function-grouping-and-ordering
