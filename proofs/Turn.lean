import Lean

/-!
A default-order list of admitted unspent clients on one device.
Only the first two distinctions matter for the test below. A client
with at least two issues left can win a contest and remain in the list,
whether it starts queued or idle. A queued client with only one issue
left can neither be skipped while it heads the list nor return after
winning. A holding can be completed without changing this projection.

Edit is deliberately permissive. Before the first nondefault turn, grant,
queue and removal events project into its reflexive transitive closure.
Even if *any* deletions and reductions were allowed they could not produce
a false positive. In the other direction the witness needs only grants of
forced heads followed by one contest, with any missing submissions.
-/
namespace Arbiter.Turn

inductive Slot where
  | forced
  | idleLast
  | repeatable
  deriving DecidableEq, Repr

open Slot

def cold : List Slot → Prop
  | [] => True
  | forced :: tail => cold tail
  | idleLast :: tail => tail.length ≤ 1
  | repeatable :: tail => tail = []

inductive Edit : List Slot → List Slot → Prop where
  | remove (x xs) : Edit (x :: xs) xs
  | submit (xs) : Edit (idleLast :: xs) (forced :: xs)
  | consume (xs) : Edit (repeatable :: xs) (idleLast :: xs)
  | keep (x) {xs ys} : Edit xs ys → Edit (x :: xs) (x :: ys)

theorem edit_length {xs ys : List Slot} (e : Edit xs ys) :
    ys.length ≤ xs.length := by
  induction e with
  | keep _ _ ih => exact Nat.succ_le_succ ih
  | remove => exact Nat.le_succ _
  | _ => simp

theorem short_cold {xs : List Slot} (h : xs.length ≤ 1) : cold xs := by
  cases xs with
  | nil => trivial
  | cons a tail =>
    cases tail with
    | nil => cases a <;> simp [cold]
    | cons => simp at h

theorem cold_preserved {xs ys : List Slot} (e : Edit xs ys) :
    cold xs → cold ys := by
  induction e with
  | remove x xs =>
    cases x with
    | forced => exact id
    | idleLast => exact short_cold
    | repeatable =>
      intro h
      have empty : xs = [] := h
      rw [empty]
      trivial
  | submit xs => exact short_cold
  | consume xs =>
    intro h
    have empty : xs = [] := h
    rw [empty]
    simp [cold]
  | keep x e ih =>
    have h := edit_length e
    cases x with
    | forced => exact ih
    | idleLast => exact fun a => Nat.le_trans h a
    | repeatable =>
      simp only [cold]
      intro a
      rw [a] at h
      exact List.length_eq_zero.mp (Nat.eq_zero_of_le_zero h)

/-- A contest can rotate away from the least live client by leaving
its winner live, or skipping an earlier live client who could stay idle.
Immediate witnesses are expressed with the earliest useful winner. -/
inductive Expose : List Slot → Prop where
  | first (x xs) : Expose (repeatable :: x :: xs)
  | second (x y xs) : Expose (idleLast :: x :: y :: xs)
  | later {xs ys} : Edit xs ys → Expose ys → Expose xs

theorem no_exposure {xs : List Slot} (h : Expose xs) : ¬ cold xs := by
  induction h with
  | first | second => simp [cold]
  | later e _ ih => exact fun c => ih (cold_preserved e c)

/-- An arbitrary first contested issue that produces a nondefault turn.
At least one loser follows the winner. A skipped client cannot have been a
forced waiter. Either someone was skipped or the winner can issue again.
The two immediate constructors above cover every such choice, possibly
using an earlier winner. -/
theorem arbitrary_contest (skipped : List Slot) (winner loser : Slot)
    (rest : List Slot) (ok : ∀ x ∈ skipped, x ≠ forced)
    (change : skipped ≠ [] ∨ winner = repeatable) :
    Expose (skipped ++ winner :: loser :: rest) := by
  cases skipped with
  | nil =>
    have h := change.resolve_left (fun g => g rfl)
    rw [h]
    exact .first _ _
  | cons x xs =>
    have h := ok x (by simp)
    cases x with
    | forced => exact (h rfl).elim
    | idleLast =>
      cases xs with
      | nil => exact .second _ _ _
      | cons y ys => cases ys <;> exact .second _ _ _
    | repeatable => cases xs <;> exact .first _ _

/-- A witness that can actually be scheduled without any deletions
or removals other than a grant to the first waiting client. -/
inductive Plan : List Slot → Nat → Prop where
  | first (x xs) : Plan (repeatable :: x :: xs) 0
  | second (x y xs) : Plan (idleLast :: x :: y :: xs) 0
  | issue {xs k} : Plan xs k → Plan (forced :: xs) (k+1)

theorem build {xs : List Slot} (h : ¬ cold xs) : ∃ k, Plan xs k := by
  induction xs with
  | nil => exact (h trivial).elim
  | cons a tail ih =>
    cases a with
    | forced =>
      obtain ⟨k, w⟩ := ih h
      exact ⟨k+1, Plan.issue w⟩
    | idleLast =>
      cases tail with
      | nil => simp [cold] at h
      | cons x rest =>
        cases rest with
        | nil => simp [cold] at h
        | cons y ys => exact ⟨0, Plan.second x y ys⟩
    | repeatable =>
      cases tail with
      | nil => simp [cold] at h
      | cons x xs => exact ⟨0, Plan.first x xs⟩

theorem plan_correct {xs : List Slot} {k : Nat} (w : Plan xs k) :
    Expose xs ∧ k+2 ≤ xs.length := by
  induction w with
  | first => exact ⟨.first _ _, by simp⟩
  | second => exact ⟨.second _ _ _, by simp⟩
  | issue _ ih => exact ⟨.later (.remove _ _) ih.1, Nat.succ_le_succ ih.2⟩

theorem detector (xs : List Slot) : Expose xs ↔ ¬ cold xs := by
  refine ⟨no_exposure, fun h => ?_⟩
  obtain ⟨_, w⟩ := build h
  exact (plan_correct w).1

/-- One client outside the list differs in spent admission. Each forced
head takes dispatch plus completion. Allow seven other commands. -/
theorem uniform_bound (n : Nat) (xs : List Slot) (outside : xs.length < n)
    (h : Expose xs) : ∃ k, Plan xs k ∧ 2*k + 7 ≤ 2*n + 1 := by
  obtain ⟨k,w⟩ := build (no_exposure h)
  have m := (plan_correct w).2
  exact ⟨k,w,by omega⟩

end Arbiter.Turn
