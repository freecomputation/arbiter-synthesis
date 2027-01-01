import Init

/-!
# A packing bound for deletion-only pairs

Each position contains a context and two different k-bit tags. A step
can turn bits off on either side. If no triple repeats, the number of
positions is bounded by the number of contexts times 2k - 1.

The proof uses only Lean core. Positions count visited pairs, including
the initial pair. No assumptions about arbitration are built in.
-/
namespace Deletion

/- Pigeonhole by removing the first input and filling its vacated slot
with the last output. This is the elementary argument from Serial.lean,
kept local so that this file checks independently. -/
private theorem pigeonhole (n : Nat) (f : Fin (n + 1) → Fin n)
    (inj : ∀ a b, f a = f b → a = b) : False := by
  induction n with
  | zero => exact Fin.elim0 (f 0)
  | succ n ih =>
    have avoid (i : Fin (n + 1)) : (f i.succ).val ≠ (f 0).val :=
      fun eq => i.succ_ne_zero (inj i.succ 0 (Fin.ext eq))
    have small (x : Fin (n + 1)) (h : x.val ≠ n) : x.val < n :=
      Nat.lt_of_le_of_ne (Nat.le_of_lt_succ x.isLt) h
    let g (i : Fin (n + 1)) : Fin n :=
      ⟨if (f i.succ).val = n then (f 0).val else (f i.succ).val, by
        by_cases h : (f i.succ).val = n
        · rw [if_pos h]
          exact small (f 0) (fun eq => avoid i (h.trans eq.symm))
        · rw [if_neg h]
          exact small (f i.succ) h⟩
    apply ih g
    intro i j eq
    apply Fin.succ_inj.mp
    apply inj
    apply Fin.ext
    have e := congrArg Fin.val eq
    change (if (f i.succ).val = n then (f 0).val else (f i.succ).val) =
      (if (f j.succ).val = n then (f 0).val else (f j.succ).val) at e
    by_cases hi : (f i.succ).val = n <;> by_cases hj : (f j.succ).val = n
    · exact hi.trans hj.symm
    · rw [if_pos hi, if_neg hj] at e
      exact False.elim (avoid j e.symm)
    · rw [if_neg hi, if_pos hj] at e
      exact False.elim (avoid i e)
    · rw [if_neg hi, if_neg hj] at e
      exact e

variable {len q d k : Nat}

/-- Distinct positions require distinct slots in a q-by-d array. -/
theorem packing (row : Fin len → Fin q) (col : Fin len → Fin d)
    (unique : ∀ i j, row i = row j → col i = col j → i = j) : len ≤ q * d := by
  let code (i : Fin len) := (row i).val * d + (col i).val
  have before (i : Fin len) : code i < (row i).val.succ * d := by
    rw [Nat.succ_mul]
    exact Nat.add_lt_add_left (col i).isLt _
  have ordered (i j : Fin len) (lt : (row i).val < (row j).val) : code i < code j :=
    Nat.lt_of_lt_of_le (before i) (Nat.le_trans (Nat.mul_le_mul_right d lt)
      (Nat.le_add_right _ _))
  have inj (i j : Fin len) (same : code i = code j) : i = j := by
    rcases Nat.lt_trichotomy (row i).val (row j).val with lt | eq | gt
    · exact False.elim (Nat.ne_of_lt (ordered i j lt) same)
    · dsimp only [code] at same
      rw [eq] at same
      exact unique i j (Fin.ext eq) (Fin.ext (Nat.add_left_cancel same))
    · exact False.elim (Nat.ne_of_lt (ordered j i gt) same.symm)
  apply Nat.le_of_not_gt
  intro gt
  let lift (i : Fin (q * d + 1)) : Fin len := ⟨i.val, Nat.lt_of_lt_of_le i.isLt gt⟩
  let f (i : Fin (q * d + 1)) : Fin (q * d) :=
    ⟨code (lift i), Nat.lt_of_lt_of_le (before _) (Nat.mul_le_mul_right d (row _).isLt)⟩
  apply pigeonhole _ f
  intro i j same
  have eq := inj (lift i) (lift j) (congrArg Fin.val same)
  exact Fin.ext (congrArg (fun a : Fin len => a.val) eq)

abbrev Tag (k : Nat) := Fin k → Bool

def tail (x : Tag (k+1)) : Tag k := fun i => x i.succ

def weight : {k : Nat} → Tag k → Nat
  | 0, _ => 0
  | _ + 1, x => (x 0).toNat + weight (tail x)

private theorem from_parts {x y : Tag (k+1)} (head : x 0 = y 0)
    (rest : tail x = tail y) : x = y := by
  funext i
  exact Fin.cases head (fun j => congrFun rest j) i

/-- At either extreme total weight both tags are identical. -/
theorem extremes (x y : Tag k) :
    weight x + weight y ≤ 2*k ∧
    ((weight x + weight y = 0 ∨ weight x + weight y = 2*k) → x = y) := by
  induction k with
  | zero => exact ⟨Nat.le_refl _, fun _ => funext (fun i => Fin.elim0 i)⟩
  | succ k ih =>
    have bit (a b : Bool) : a.toNat + b.toNat ≤ 2 ∧
        ((a.toNat + b.toNat = 0 ∨ a.toNat + b.toNat = 2) → a = b) := by
      cases a <;> cases b <;> decide
    obtain ⟨bound, equal⟩ := bit (x 0) (y 0)
    obtain ⟨rest, same⟩ := ih (tail x) (tail y)
    rw [weight, weight]
    constructor
    · omega
    · intro atEnd
      exact from_parts (equal (by omega)) (same (by omega))

/-- Deleting bits weakly decreases weight, with equality only for no change. -/
theorem subset (x y : Tag k) (sub : ∀ i, y i = true → x i = true) :
    weight y ≤ weight x ∧ (weight y = weight x → x = y) := by
  induction k with
  | zero => exact ⟨Nat.le_refl _, fun _ => funext (fun i => Fin.elim0 i)⟩
  | succ k ih =>
    have bit (a b : Bool) : (b = true → a = true) →
        b.toNat ≤ a.toNat ∧ (b.toNat = a.toNat → a = b) := by
      cases a <;> cases b <;> decide
    obtain ⟨bound, equal⟩ := bit (x 0) (y 0) (sub 0)
    obtain ⟨rest, same⟩ := ih (tail x) (tail y) (fun j => sub j.succ)
    rw [weight, weight]
    constructor
    · omega
    · intro eq
      exact from_parts (equal (by omega)) (same (by omega))

/-- Only adjacent pairs are constrained. -/
def Deletes (x : Fin len → Tag k) : Prop :=
  ∀ i j : Fin len, i.val + 1 = j.val → ∀ bit, x j bit = true → x i bit = true

theorem past {x : Fin len → Tag k} (del : Deletes x)
    (i j : Fin len) (le : i.val ≤ j.val) : ∀ bit, x j bit = true → x i bit = true := by
  obtain ⟨b, hb⟩ := j
  change i.val ≤ b at le
  induction b with
  | zero =>
    have eq : i = ⟨0, hb⟩ := Fin.ext (Nat.eq_zero_of_le_zero le)
    rw [eq]
    exact fun _ h => h
  | succ b ih =>
    by_cases last : i.val = b+1
    · have eq : i = ⟨b+1, hb⟩ := Fin.ext last
      rw [eq]
      exact fun _ h => h
    · have lt : b < len := by omega
      intro bit present
      exact ih lt (by omega) bit (del ⟨b, lt⟩ ⟨b+1, hb⟩ rfl bit present)

/-- The total number of visited positions, including both endpoints. -/
theorem deletion_bound (ctx : Fin len → Fin q) (x y : Fin len → Tag k)
    (diff : ∀ i, x i ≠ y i) (dx : Deletes x) (dy : Deletes y)
    (unique : ∀ i j, ctx i = ctx j → x i = x j → y i = y j → i = j) :
    len ≤ q * (2*k - 1) := by
  let rank (i : Fin len) := weight (x i) + weight (y i)
  have range (i : Fin len) : 1 ≤ rank i ∧ rank i < 2*k := by
    obtain ⟨bound, eq⟩ := extremes (x i) (y i)
    have low : rank i ≠ 0 := fun h => diff i (eq (.inl h))
    have high : rank i ≠ 2*k := fun h => diff i (eq (.inr h))
    dsimp only [rank] at low high ⊢
    omega
  let slot (i : Fin len) : Fin (2*k - 1) :=
    ⟨rank i - 1, by have h := range i; omega⟩
  have ordered (i j : Fin len) (le : i.val ≤ j.val)
      (c : ctx i = ctx j) (r : rank i = rank j) : i = j := by
    obtain ⟨xl, xe⟩ := subset (x i) (x j) (past dx i j le)
    obtain ⟨yl, ye⟩ := subset (y i) (y j) (past dy i j le)
    dsimp only [rank] at r
    exact unique i j c (xe (by omega)) (ye (by omega))
  apply packing ctx slot
  intro i j c s
  have e : rank i - 1 = rank j - 1 := congrArg Fin.val s
  have ri := range i
  have rj := range j
  have r : rank i = rank j := by omega
  exact (Nat.le_total i.val j.val).elim
    (fun h => ordered i j h c r) (fun h => (ordered j i h c.symm r.symm).symm)

end Deletion
