# Lemmas to import

A clause's lists and numbers are those of `native.List` and `Prim.Native.Nat`. `some` and `none` below are the prelude's `Some` and `None`.

## Find a ruleset first

`just lookup --rulesets` prints all public sets with their definitions. Append words to filter by name, module or member, e.g. `just lookup --rulesets at_front`. Import the set you need and try `grind growing` locally before adding it to `default_tactic`. Check whether the set already includes `auto`.

| Goal | Import |
|---|---|
| Join runs or clones, insert, remove, deduplicate or zero | `from Rattle.alloc.specs.Lemmas.Rules use joining, growing, removing, deduplicating, zeroing` |
| Read or write a byte prefix | `from Rattle.std.specs.Lemmas.Streams use bytes` |
| Start and advance an iterator | `from Rattle.core.specs.Lemmas.Traits.Iterator use running` |
| Bound an exponent from a bound on a power | `from Rattle.core.specs.Lemmas.Numbers.Integers.Digits use more` |
| Copy and clone exactly | `from Rattle.core.specs.Lemmas.Auto use with_exact_clones` |
| `Send` and `Sync` of core ownership formulas | `from Rattle.core.specs.Lemmas.Threads.Threadless use in_core` |
| Allocator ownership | `from Rattle.alloc.specs.Lemmas.Threadless use in_alloc` |
| Latches, allocation and tokens | `from Rattle.std.specs.Lemmas.Threadless use in_std` |

For a specific step, `just lookup NAME` prints the signature and enclosing section parameters.

| Goal | Import |
|---|---|
| Follow the `ensures` through an iterator chain | `from Rattle.core.specs.Lemmas.Traits.Listing use items, mapped, filtered, finds, folds, collects` |
| Read from a stream whose state determines its bytes | `from Rattle.std.specs.Lemmas.StreamsKnown use IsSource, copies_take, front_source` |
| Keep keys through a map edit | `from Rattle.std.specs.Lemmas.Distinct use with_same_keys, after_retaining` |
| Model an empty hash map or compare sets | `from Rattle.std.specs.Lemmas.Hashed use empty_is_map, sets_equal` |
| Look up a changed ordered key | `from Rattle.std.specs.Lemmas.Ordered use lookup-inserted, lookup-removed, lookup-replaced` |
| Establish tree comparison laws | `from Rattle.std.specs.Lemmas.BTree use total, equal, order` |
| Parse a printed number or address | `from Rattle.core.specs.Lemmas.Numbers.Decimal use natural_round_trip, integer_round_trip` and `from Rattle.std.specs.System.Lemmas.Net use ipv6_is_read` |
| Carry a worker's postcondition to a join | `from Rattle.std.specs.Lemmas.Promises use may_join, promise_fulfilled, promise_kept` |

## `native.List`

```antt
abbrev length : List A → ℕ
abbrev get_or : List A → ℕ → A → A
abbrev get_elem? : List A → ℕ → Option A
abbrev take : ℕ → List A → List A
abbrev drop : ℕ → List A → List A
abbrev set : List A → ℕ → A → List A
unfoldable replicate : ℕ → A → List A
length-eq-zero_iff : (l : List A) → (length l ≡ 0) ↔ (l ≡ [])
length-append : (s t : List A) → length (s ++ t) ≡ length s + length t
length-take : (i : ℕ) (l : List A) → length (take i l) ≡ min i (length l)
length-take_of_le : (i : ℕ) (l : List A) → i ≤ length l → length (take i l) ≡ i
length-drop : (i : ℕ) (l : List A) → length (drop i l) ≡ length l - i
length-set : (l : List A) (i : ℕ) (a : A) → length (set l i a) ≡ length l
length-replicate : (n : ℕ) (a : A) → length (replicate n a) ≡ n
length-reverse : (l : List A) → length (reverse l) ≡ length l
take-nil : (n : ℕ) → Path (List A) (take n []) []
drop-nil : (n : ℕ) → Path (List A) (drop n []) []
take-append-drop : (i : ℕ) (l : List A) → take i l ++ drop i l ≡ l
take_of_length-le : (l : List A) {i : ℕ} → length l ≤ i → take i l ≡ l
drop_of_length-le : (l : List A) {i : ℕ} → length l ≤ i → drop i l ≡ []
take-length : (l : List A) → take (length l) l ≡ l
drop-length : (l : List A) → drop (length l) l ≡ []
take-take : (m n : ℕ) (l : List A) → take m (take n l) ≡ take (min m n) l
drop-drop : (m n : ℕ) (l : List A) → drop m (drop n l) ≡ drop (n + m) l
take-add : (n m : ℕ) (l : List A) → take (n + m) l ≡ take n l ++ take m (drop n l)
drop-take : (m n : ℕ) (l : List A) → drop m (take n l) ≡ take (n - m) (drop m l)
take-append : (n : ℕ) (s t : List A) → take n (s ++ t) ≡ take n s ++ take (n - length s) t
drop-append : (n : ℕ) (s t : List A) → drop n (s ++ t) ≡ drop n s ++ drop (n - length s) t
take-append_of_le : (n : ℕ) (s t : List A) → n ≤ length s → take n (s ++ t) ≡ take n s
drop-append_of_le : (n : ℕ) (s t : List A) → n ≤ length s → drop n (s ++ t) ≡ drop n s ++ t
take_left : (s t : List A) → take (length s) (s ++ t) ≡ s
drop_left : (s t : List A) → drop (length s) (s ++ t) ≡ t
take-suc : (l : List A) (j : ℕ) (d : A) → j < length l → take (suc j) l ≡ take j l ++ [ get_or l j d ]
drop-eq-get_or-cons : (l : List A) (j : ℕ) (d : A) → j < length l → drop j l ≡ get_or l j d ∷ drop (suc j) l
get_or-eq_default : (l : List A) (d : A) {n : ℕ} → length l ≤ n → get_or l n d ≡ d
get_or_irrel : (l : List A) (d e : A) {n : ℕ} → n < length l → get_or l n d ≡ get_or l n e
get_elem?-eq-get_or : (l : List A) (d : A) {n : ℕ} → n < length l → get_elem? l n ≡ some (get_or l n d)
get_elem?-eq-none : (l : List A) {n : ℕ} → length l ≤ n → get_elem? l n ≡ none
get_or-append : (s t : List A) (d : A) (n : ℕ) → n < length s → get_or (s ++ t) n d ≡ get_or s n d
get_or-append_right : (s t : List A) (d : A) (n : ℕ) → length s ≤ n → get_or (s ++ t) n d ≡ get_or t (n - length s) d
get_or-take : (n : ℕ) (l : List A) (i : ℕ) (d : A) → i < n → get_or (take n l) i d ≡ get_or l i d
get_or-drop : (n : ℕ) (l : List A) (i : ℕ) (d : A) → get_or (drop n l) i d ≡ get_or l (n + i) d
get_or-replicate : (a d : A) {i : ℕ} (n : ℕ) → i < n → get_or (replicate n a) i d ≡ a
get_or-reverse : (l : List A) (i : ℕ) (d : A) → i < length l → get_or (reverse l) i d ≡ get_or l (length l - 1 - i) d
get_or-mem : (l : List A) (d : A) {n : ℕ} → n < length l → Mem (get_or l n d) l
mem_of_mem-take : {a : A} (n : ℕ) (l : List A) → Mem a (take n l) → Mem a l
mem_of_mem-drop : {a : A} (n : ℕ) (l : List A) → Mem a (drop n l) → Mem a l
ext_get_or : (d : A) (s t : List A) → length s ≡ length t → ((i : ℕ) → i < length s → get_or s i d ≡ get_or t i d) → s ≡ t
get_or-set_same : (l : List A) (i : ℕ) (a d : A) → i < length l → get_or (set l i a) i d ≡ a
get_or-set-ne : (l : List A) (i j : ℕ) (a d : A) → i ≢ j → get_or (set l i a) j d ≡ get_or l j d
set-get_or : (l : List A) (i : ℕ) (d : A) → set l i (get_or l i d) ≡ l
set-set : (l : List A) (i : ℕ) (a b : A) → set (set l i a) i b ≡ set l i b
set_comm : (l : List A) (i j : ℕ) (a b : A) → i ≢ j → set (set l i a) j b ≡ set (set l j b) i a
set_of_length-le : (l : List A) (i : ℕ) (a : A) → length l ≤ i → set l i a ≡ l
set-eq-take-append-cons-drop : (l : List A) (i : ℕ) (a : A) → i < length l → set l i a ≡ take i l ++ a ∷ drop (suc i) l
take-set : (n : ℕ) (l : List A) (i : ℕ) (a : A) → take n (set l i a) ≡ set (take n l) i a
take-set_of_le : (n : ℕ) (l : List A) (i : ℕ) (a : A) → n ≤ i → take n (set l i a) ≡ take n l
drop-set_of_lt : (n : ℕ) (l : List A) (i : ℕ) (a : A) → i < n → drop n (set l i a) ≡ drop n l
drop-set-add : (n : ℕ) (l : List A) (i : ℕ) (a : A) → drop n (set l (n + i) a) ≡ set (drop n l) i a
replicate-append-replicate : (n m : ℕ) (a : A) → replicate n a ++ replicate m a ≡ replicate (n + m) a
take-replicate : (m n : ℕ) (a : A) → take m (replicate n a) ≡ replicate (min m n) a
drop-replicate : (m n : ℕ) (a : A) → drop m (replicate n a) ≡ replicate (n - m) a
length-map : (l : List A) (f : A → B) → length (map f l) ≡ length l
get_or-map : (l : List A) (d : A) (n : ℕ) (f : A → B) → get_or (map f l) n (f d) ≡ f (get_or l n d)
get_or-map_of_lt : (l : List A) (d : A) (e : B) (n : ℕ) (f : A → B) → n < length l → get_or (map f l) n e ≡ f (get_or l n d)
map-take : (f : A → B) (n : ℕ) (l : List A) → map f (take n l) ≡ take n (map f l)
map-drop : (f : A → B) (n : ℕ) (l : List A) → map f (drop n l) ≡ drop n (map f l)
map-set : (f : A → B) (l : List A) (i : ℕ) (a : A) → map f (set l i a) ≡ set (map f l) i (f a)
get_or-map_same {ℓ} : {A : Type ℓ} (l : List A) (d : A) (n : ℕ) (f : A → A) → n < length l → get_or (map f l) n d ≡ f (get_or l n d)
length-zip_with {ℓ κ μ} : {A : Type ℓ} {B : Type κ} {C : Type μ} (f : A → B → C) (s : List A) (t : List B) → length (zip_with f s t) ≡ min (length s) (length t)
```

## `Rattle.core.specs.Lemmas.Unsafe.Elements`

These are stated with `get_elem?`, as an index's fact is, so they suit loops over indices. Safe code may use them.

```antt
same_or_not : (k i : ℕ) → (k ≡ i) ⊎ (k ≢ i)
at_bound : (list : List A) (i : ℕ) {x : A} → get_elem? list i ≡ some x → i < length list
has_some : (list : List A) (i : ℕ) → i < length list → (x : A) × (get_elem? list i ≡ some x)
same_elements : (one other : List A) → ((i : ℕ) → get_elem? one i ≡ get_elem? other i) → one ≡ other
drop_at : (list : List A) (i : ℕ) {x : A} → get_elem? list i ≡ some x → drop i list ≡ x ∷ drop (suc i) list
at_set_same : (list : List A) (i : ℕ) (v : A) → i < length list → get_elem? (set list i v) i ≡ some v
at_set_other : (list : List A) (i k : ℕ) (v : A) → k ≢ i → get_elem? (set list i v) k ≡ get_elem? list k
at_set : (list : List A) (i k : ℕ) (v : A) {x : A} → get_elem? (set list i v) k ≡ some x → ((k ≡ i) × (x ≡ v)) ⊎ ((k ≢ i) × (get_elem? list k ≡ some x))
at_take : (list : List A) (n i : ℕ) → i < n → get_elem? (take n list) i ≡ get_elem? list i
at_drop : (list : List A) (n : ℕ) → get_elem? (drop n list) 0 ≡ get_elem? list n
at_front : (front back : List A) (i : ℕ) → i < length front → get_elem? (front ++ back) i ≡ get_elem? front i
at_back : (front back : List A) (i j : ℕ) → i ≡ length front + j → get_elem? (front ++ back) i ≡ get_elem? back j
at_end : (front : List A) (x : A) → get_elem? (front ++ [ x ]) (length front) ≡ some x
at_reverse : (list : List A) (i j : ℕ) → i + j + 1 ≡ length list → get_elem? (reverse list) i ≡ get_elem? list j
with_last : (list : List A) (n : ℕ) {x : A} → length list ≤ suc n → get_elem? list n ≡ some x → list ≡ take n list ++ [ x ]
set_permutes : (list : List A) (i : ℕ) (v : A) {x : A} → get_elem? list i ≡ some x → Perm (x ∷ set list i v) (v ∷ list)
swap_permutes : (list : List A) (i j : ℕ) {x y : A} → get_elem? list i ≡ some x → get_elem? list j ≡ some y → Perm (set (set list i y) j x) list
take_at : (list : List A) (i : ℕ) {x : A} → get_elem? list i ≡ some x → take (suc i) list ≡ take i list ++ [ x ]
take_written : (list : List A) (i : ℕ) (x : A) → i < length list → take (suc i) (set list i x) ≡ take i list ++ [ x ]
take_next : (list : List A) (i : ℕ) {x : A} → get_elem? list i ≡ some x → take (i + 1) list ≡ take i list ++ [ x ]
written_next : (list : List A) (i : ℕ) (x : A) → i < length list → take (i + 1) (set list i x) ≡ take i list ++ [ x ]
drop_next : (list : List A) (i : ℕ) {x : A} → get_elem? list i ≡ some x → drop i list ≡ x ∷ drop (i + 1) list
is_nil : (list : List A) → length list ≡ 0 → list ≡ []
```

## `Rattle.core.specs.Lemmas.Lists`

```antt
map_same : (f : A → A) (xs : List A) → ((x : A) → f x ≡ x) → map f xs ≡ xs
all-append : (front back : List A) (test : A → Bool) → all (front ++ back) test ≡ (all front test && all back test)
at_replicate : (count i : ℕ) (x : A) → i < count → get_elem? (replicate count x) i ≡ some x
before_pushed : (list more : List A) (count : ℕ) → count ≡ length list → take count (list ++ more) ≡ list
at_pushed : (list : List A) (x : A) (i : ℕ) → i ≡ length list → get_elem? (list ++ [ x ]) i ≡ some x
```

## `std.List`

```antt
append-nil : (l : List A) → l ++ [] ≡ l
append_assoc : (l₁ l₂ l₃ : List A) → l₁ ++ l₂ ++ l₃ ≡ l₁ ++ (l₂ ++ l₃)
reverse-cons : (x : A) (l : List A) → reverse (x ∷ l) ≡ reverse l ++ [ x ]
reverse-append : (s t : List A) → reverse (s ++ t) ≡ reverse t ++ reverse s
reverse-reverse : (l : List A) → reverse (reverse l) ≡ l
map-map : (g : B → C) (f : A → B) (l : List A) → map g (map f l) ≡ map (λ x. g (f x)) l
```

For `Perm.refl`, `Perm.symm`, `Perm.trans`, `Perm.cons`, `Perm.swap` and `Perm.append`, add the line `use std.List.Perm`. This module's own `length`, `take`, `drop`, `get_or` and `get_elem?` count in unary and don't fit a clause.

## Numbers and bits

`omega` proves linear facts, also with `/` and `%` by a numeral, so few need a lemma. The rest are in `antt/lib/native/src`: `Nat.antt`, `DivMod.antt` and `Bits.antt`. To show that two words are equal, or what one bit of a word is, use `test_bit`:

```antt
eq_of_test_bit-eq_of_lt : (w a b : ℕ) → a < 2 ^ w → b < 2 ^ w → ((i : ℕ) → i < w → test_bit a i ≡ test_bit b i) → a ≡ b
test_bit-bit_and : (a b i : ℕ) → test_bit (bit_and a b) i ≡ (test_bit a i && test_bit b i)
test_bit-div-two-pow : (k n i : ℕ) → test_bit (n / 2 ^ k) i ≡ test_bit n (k + i)
```

What `count_ones`, `rotate_left` and their kin mean is in `rattle/library/core/specs/Numbers/Bits.antt`.

For a finite lookup table use `from native.Bool use eq_of_all_below`. With computable `f g : ℕ → ℕ`, `eq_of_all_below 256 f g refl` checks every byte and gives `(i : ℕ) → i < 256 → f i ≡ g i`. Apply it to the actual index and its bound. The `refl` needs the definitions open.

| Domain | Import |
|---|---|
| Signed arithmetic | `from native.Int use linear, division, ring_laws` |
| Fractions in lowest terms | `from native.Rat use fraction, num, den, reduce` |
| Indices carrying a bound | `from native.Fin use Fin, mk, is_lt, val_path` |
| Divisibility | `from native.Gcd use gcd, gcd-dvd_left, gcd-dvd_right, dvd-gcd` |

## Floats

A clause sees an `f64` as a `Float` of `RattleIeee.Float`, compares by `le x y ≡ true` from `RattleIeee.Compare`, and computes by `add binary64 x y`, with `add` from `RattleIeee.Arithmetic`. `RattleFloats.Ieee` gathers these names for one import. The default tactic knows no float laws, and `grind` runs out of steps if it unfolds an operation. Cite lemmas instead. Each file has a line on what it holds, under its license.

| For | Folder | Start with |
|---|---|---|
| No NaN, order and bounds | `rattle/logic/sep/src/Proofs/Ieee`, as `RattleSep.Proofs.Ieee` | `Nan`, `Order`, `Chain`, `Exact` |
| Values as reals, and rounding errors | `rattle/logic/floats/src/Proofs`, as `RattleFloats.Proofs` | `FloatOps`, `Rounding`, `Bounds` |

To bound a result, work with the rational `val x` of `RattleFloats.Value`. `add_val` and `div_val` (`FloatOps`) say that a result is finite and is `fl` of the exact value, given `in_range` (`ErrorFree`). `fl_mono`, `fl_nonneg` (`Rounding`) and `fl-nat` (`RoundRat`) bound `fl`, `of_int_exact` (`Whole`) reads a cast, and `le_iff` (`Compare`) goes back to `le`. `lin (p & q) (reify atom) unfold follows in tt`, from `RattleFloats.Solve.Rat`, proves linear facts on rationals from at least one fact.

### Polynomial identities and bounds

Use the mounted `RattleFloats.Solve` libraries. The separate `solver` library is absent from this pin. For `reals.Rational.Rat` (distinct from `native.Rat`) start with

```antt
from RattleFloats.Solve.Rat use ring, lin, atom, alike, follows, multiple, square, ◌&◌, ◌✕◌
```

- `ring (reify atom) (unfold alike in tt)` normalizes a polynomial identity.
- `lin (h & k & h ✕ k & multiple z e & square x) (reify atom) (unfold follows in tt)` uses supplied facts. Join facts with `&`, supply their product with `✕`, scale an equality `e` by `z` with `multiple`, and supply `0 ≤ x * x` with `square`.
- For reals use `from RattleFloats.Solve.Real use ring, lin, atom, alike, follows, multiple, square, ◌&◌, ◌✕◌, of_≡, to_≡` instead. Feed `lin` an equation as `of_≡ e` and recover one with `to_≡`.

### Track cancellation across operations

For double-double code use `from RattleFloats.Tracking use Setting, Atom, Step, Claim, accepts, tests`. Encode the straight-line `binary64` steps and the desired error bound. Each rounding gets a symbolic error atom, so later subtraction can cancel it. See `rattle/library/core/proofs/Numbers/Elementary/Proofs/Sine/Code.antt` for how to connect the test to the computation.

For a specification that allows **any** answer within ε, copy `rattle/examples/ray_tracer/optics/specs/{May,Picture}.antt`. This is example code outside the mounted libraries. `May A = A → Type 1` describes the allowed answers. In its `do` notation, `x ← choices` picks a member, a condition restricts it, and `only x` returns a singleton. Prove membership of the implementation's result.

## The library's own

The last section of `rattle/library/core/README.md` and of `rattle/library/std/README.md` lists each file of lemmas. A library's `proofs/` can't be imported, but they are good examples to copy from.
