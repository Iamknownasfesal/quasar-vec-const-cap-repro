# quasar-vec-const-cap-repro

Tiny repro for a quiet macro bug in [Quasar](https://github.com/blueshift-gg/quasar).

If you put a `Vec<T, N>` inside a `#[account]` struct and use a `const usize` for `N` instead of an integer literal, the macro silently classifies the field as fixed-size instead of as a tail-region `PodVec`. You don't notice anything is wrong until you write your handler code, and at that point the compiler hands you two unrelated-looking type errors that don't say a word about `Vec`.

It's the kind of thing you can lose half an afternoon to.

## Reproduce it

```sh
quasar build
```

You'll get three errors. The interesting two:

```
error[E0308]: mismatched types
  --> src/lib.rs:44:26
   |
44 |                 signers: &[],
   |                          ^^^ expected `Vec<Address, 10>`, found `&[_; 0]`
   |
   = note: expected struct `PodVec<quasar_lang::prelude::Address, 10>`

error[E0061]: this method takes 1 argument but 4 arguments were supplied
  --> src/lib.rs:41:20
   |
41 |         self.vault.set_inner(
   |                    ^^^^^^^^^
```

Now open `src/lib.rs` and change `MAX_SIGNERS` to the literal `10` on the marked line:

```diff
-    pub signers: Vec<Address, MAX_SIGNERS>,
+    pub signers: Vec<Address, 10>,
```

Rerun:

```sh
quasar build
```

It compiles. Same struct, same handler, same `set_inner` call. The only thing that changed is one identifier swapped for one literal.

## What's actually going on

The macro path that classifies a field as a tail-region `PodVec` lives in `derive/src/helpers.rs`. The cap argument goes through `extract_const_usize` at line 266:

```rust
fn extract_const_usize(arg: &GenericArgument) -> Option<usize> {
    if let GenericArgument::Const(Expr::Lit(ExprLit {
        lit: Lit::Int(lit_int), ..
    })) = arg
    {
        lit_int.base10_parse::<usize>().ok()
    } else {
        None
    }
}
```

Only `Lit::Int` matches. `MAX_SIGNERS` parses as `GenericArgument::Const(Expr::Path(..))`, not `Expr::Lit`, so the pattern guard fails and it returns `None`.

That `None` propagates up through `classify_pod_vec` (line 349) via `?`, which makes that function return `None` too. Then `derive/src/account/mod.rs:114` sees `pod_dyn: None` and records the field as fixed. The dynamic-account codegen path (the 4-arg `set_inner` and the `&'a [T]` shape on `Inner`) never gets emitted. So when you write the dynamic form in your handler (which is what the docs and `examples/multisig` show), rust complains about the call shape, not about the const.

The error message points at `set_inner`. Nothing in the output mentions `Vec`, `MAX_SIGNERS`, or the line where the type is declared. There's also no compile error about the const itself, so a search for "MAX_SIGNERS" doesn't lead anywhere useful.

## Versions

- Quasar pinned to commit [`3c6d089`](https://github.com/blueshift-gg/quasar/commit/3c6d089) (current `master` HEAD at the time of writing).
- Rust toolchain: whatever `cargo-build-sbf` brings (Solana platform-tools).
