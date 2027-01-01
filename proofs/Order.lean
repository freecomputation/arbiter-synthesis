import Lean

/-!
Rotating priority on a finite collection of live clients.

Lists represent finite subsets. Their enumeration order does not define
priority. The order starts at the pointer and wraps at the end of the ring.
The normalized pointer is the first live client, or none for an empty ring
of live clients. The same function chooses the winner among waiters.
-/

namespace Arbiter.Ring

def Before (p i j : Nat) : Prop :=
  (p ≤ i ∧ i ≤ j) ∨ (p ≤ i ∧ j < p) ∨ (j < p ∧ i ≤ j)

instance (p i j : Nat) : Decidable (Before p i j) := by
  unfold Before
  infer_instance

private theorem distance {n p i : Nat} (hp : p < n) (hi : i < n) :
    (i + n - p) % n = if p ≤ i then i - p else i + n - p := by
  split
  · rw [Nat.mod_eq_sub_mod (show i + n - p ≥ n by omega),
        Nat.mod_eq_of_lt (show i + n - p - n < n by omega)]
    omega
  · exact Nat.mod_eq_of_lt (by omega)

/-- The comparator is exactly the order by forward cyclic distance. -/
theorem cyclic_distance {n p i j : Nat} (hp : p < n) (hi : i < n) (hj : j < n) :
    Before p i j ↔ (i + n - p) % n ≤ (j + n - p) % n := by
  rw [distance hp hi, distance hp hj]
  unfold Before
  split <;> split <;> omega

private theorem le_self (p i : Nat) : Before p i i := by
  unfold Before
  omega

private theorem trans {p i j k : Nat} (x : Before p i j) (y : Before p j k) :
    Before p i k := by
  unfold Before at *
  omega

private theorem antisymm {p i j : Nat} (x : Before p i j) (y : Before p j i) :
    i = j := by
  unfold Before at *
  omega

/-- Moving the start to an element that precedes both preserves their order. -/
theorem reanchor {p a i j : Nat} (x : Before p a i) (y : Before p a j) :
    Before p i j ↔ Before a i j := by
  unfold Before at *
  omega

def first (p : Nat) : List Nat → Option Nat
  | [] => none
  | i :: tail =>
    match first p tail with
    | none => some i
    | some j => if Before p i j then some i else some j

def IsFirst (p : Nat) (xs : List Nat) (i : Nat) : Prop :=
  i ∈ xs ∧ ∀ j ∈ xs, Before p i j

private def Correct (p : Nat) (xs : List Nat) : Option Nat → Prop
  | none => xs = []
  | some i => IsFirst p xs i

private theorem correct (p : Nat) (xs : List Nat) : Correct p xs (first p xs) := by
  induction xs with
  | nil => rfl
  | cons i tail ih =>
    rw [first]
    cases ht : first p tail with
    | none =>
      rw [ht] at ih
      change tail = [] at ih
      subst tail
      exact ⟨List.mem_cons_self i [], by
        intro j hj
        have : j = i := by simpa using hj
        subst j
        exact le_self p i⟩
    | some k =>
      rw [ht] at ih
      change IsFirst p tail k at ih
      by_cases hik : Before p i k
      · simp only [if_pos hik]
        refine ⟨List.mem_cons_self i tail, ?_⟩
        intro j hj
        rcases List.mem_cons.mp hj with rfl | h
        · exact le_self p j
        · exact trans hik (ih.2 j h)
      · simp only [if_neg hik]
        refine ⟨List.mem_cons_of_mem i ih.1, ?_⟩
        intro j hj
        rcases List.mem_cons.mp hj with rfl | h
        · unfold Before at *
          omega
        · exact ih.2 j h

theorem empty_of_none {p : Nat} {xs : List Nat} (h : first p xs = none) : xs = [] := by
  have v := correct p xs
  rw [h] at v
  exact v

theorem first_spec {p i : Nat} {xs : List Nat} (h : first p xs = some i) :
    IsFirst p xs i := by
  have v := correct p xs
  rw [h] at v
  exact v

/-- Equal normalized pointers induce the same order on every live pair. -/
theorem same_order {p q i j : Nat} {live : List Nat}
    (h : first p live = first q live) (hi : i ∈ live) (hj : j ∈ live) :
    Before p i j ↔ Before q i j := by
  cases hp : first p live with
  | none =>
    rw [empty_of_none hp] at hi
    exact False.elim (List.not_mem_nil i hi)
  | some a =>
    have u := first_spec hp
    have v := first_spec (h.symm.trans hp)
    exact (reanchor (u.2 i hi) (u.2 j hj)).trans (reanchor (v.2 i hi) (v.2 j hj)).symm

def Subset (xs ys : List Nat) : Prop := ∀ i ∈ xs, i ∈ ys

/-- With equal normalized pointers, any eligible waiter set has the same
winner. Taking the subset to be the surviving live clients gives the same
normalized pointer after a decrease of eligibility. -/
theorem restrict {p q : Nat} {live xs : List Nat}
    (h : first p live = first q live) (sub : Subset xs live) :
    first p xs = first q xs := by
  cases hp : first p xs with
  | none =>
    rw [empty_of_none hp]
    rfl
  | some a =>
    have u := first_spec hp
    cases hq : first q xs with
    | none =>
      have ha := u.1
      rw [empty_of_none hq] at ha
      exact False.elim (List.not_mem_nil a ha)
    | some b =>
      have v := first_spec hq
      have hab := (same_order h (sub a u.1) (sub b v.1)).mp (u.2 b v.1)
      exact congrArg some (antisymm hab (v.2 a u.1))

/-- Testing every nonempty subset is equivalent to testing the whole live
set. Empty live sets agree at every pointer. -/
theorem exact_turn (p q : Nat) (live : List Nat) :
    first p live = first q live ↔
      ∀ xs : List Nat, Subset xs live → xs ≠ [] → first p xs = first q xs := by
  constructor
  · intro xsame xs sub _
    exact restrict xsame sub
  · intro same
    cases live with
    | nil => rfl
    | cons i tail => exact same (i :: tail) (fun _ mem => mem) (by simp)

end Arbiter.Ring
