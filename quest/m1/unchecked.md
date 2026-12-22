# [L] Drop the bounds checks and enforce the crate boundary

## Goal

Every generated crate ships without bounds, range or division checks, and safe Rust outside it can't break what the proofs assume.

## Plan

- **Indexing** becomes `get_unchecked` through a trait that only slices, arrays, `Vec` and `str` implement, so any other index fails to compile. Division and remainder get `assert_unchecked(divisor != 0)`.
- **Test builds keep the checks.** `get_unchecked` checks its index under `debug_assertions`, so run every test and fuzz target that way too, and Miri on the small ones. A translator bug can now corrupt memory where it used to panic, so this comparison is what we rely on.
- **Refuse at the boundary** whatever outside Rust could get wrong, naming the item:
  - a public function that has a `requires`
  - a public field that an invariant mentions
  - a public generic, closure or trait whose contract or laws a proof uses, such as `T: Ord`, unless the trait is sealed
  - a public type that isn't `Drop` in Rattle, since Rust code can drop it without using it up
- Rust code can also `mem::forget` a guard. Rattle's safe code can leak one too, so its proofs shouldn't depend on that. Test it on a lock guard.
- **Newtypes instead of `requires`.** The refusal suggests one. Rattle proved this macro with no handwritten proof, and rejected it with `<=` in the constructor:

  ```rattle
  macro_rules! below {
      ($name:ident: $integer:ty, $limit:literal) => {
          #[derive(Drop, Clone, Copy)]
          pub struct $name { value: $integer, ghost bounded: { value < $limit } }
          impl $name {
              pub fn new(value: $integer) -> Option<$name> {
                  if value < $limit { Some($name { value }) } else { None }
              }
              pub fn get(self) -> $integer ensures { result < $limit } { self.value }
          }
      };
  }
  ```

  Add `TryFrom` and `Into`. A condition on two arguments takes a type that holds both, such as a slice and an index into it. A macro can't write contracts into another crate, so each crate has its own copy.
- **A caller's panic aborts.** Rattle has no unwinding, so no proof covers a half-updated value that a caught panic leaves behind. Wrap each call into caller-supplied code (closures, trait methods, `Drop` and `Clone` of a type parameter) so that a panic there aborts. Name this in each crate's docs.
- Test each refusal, and show with a planted off-by-one in the translator that the checked build catches it.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64

## Required

- [Translate Rattle source to readable Rust](/quest/m1/translate.md) - the translator that this changes
